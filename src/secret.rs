//! シークレットの読み込み

use google_cloud_secretmanager_v1::client::SecretManagerService;
use resource_locator::{EnvVarName, SecretLocation, SecretManagerItem};
use secrecy::SecretString;

use crate::read::{into_utf8, read_local_file};
use crate::{Error, Result};

/// シークレットロケーションが示すシークレットの内容を、UTF-8の文字列として読み込む。
///
/// | ロケーション | 読み込む場所 |
/// | --- | --- |
/// | `none://` | 読み込まずに、`None`を返す |
/// | `env://<name>` | 環境変数 |
/// | `local://<path>` | ローカルファイル |
/// | `sm://<project>/<secret>/<version>`など | Secret Managerのシークレットのバージョン |
///
/// - 読み込んだ内容は、ログなどに誤って出力しないように、[`SecretString`]で返す。
///   内容は、[`secrecy::ExposeSecret::expose_secret`]で取り出す。
/// - 内容の前後の空白や改行は、取り除かずにそのまま返す。
/// - Secret Managerのシークレットを読み込む場合は、ロケーションにプロジェクトを指定する必要がある。
///   プロジェクトを省略したロケーション（例: `sm://<secret>/<version>`）は、[`Error::MissingProject`]を返す。
/// - Secret Managerの認証には、アプリケーションのデフォルト認証情報（ADC）を使う。
///   呼び出すたびにSecret Managerのクライアントを構築するため、起動時に認証情報を読み込むなど、
///   呼び出す回数が少ない用途を想定する。
///
/// ```
/// use resource_loader::resource_locator::SecretLocation;
///
/// # #[tokio::main(flavor = "current_thread")]
/// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let location: SecretLocation = "none://".parse()?;
/// assert!(resource_loader::load_secret(&location).await?.is_none());
/// # Ok(())
/// # }
/// ```
///
/// # Errors
///
/// 次の場合は、エラーを返す。
///
/// - 環境変数が設定されていない場合や、値がUnicodeではない場合（[`Error::ReadEnvVar`]）
/// - ローカルファイルを読み込めない場合（[`Error::ReadLocalFile`]）
/// - Secret Managerのロケーションに、プロジェクトが指定されていない場合（[`Error::MissingProject`]）
/// - Secret Managerのクライアントを構築できない場合（[`Error::BuildSecretManagerClient`]）
/// - Secret Managerのシークレットのバージョンを取得できない場合（[`Error::AccessSecretVersion`]）
/// - Secret Managerのシークレットのバージョンに、内容がない場合（[`Error::MissingSecretPayload`]）
/// - 内容がUTF-8ではない場合（[`Error::NotUtf8`]）
pub async fn load_secret(location: &SecretLocation) -> Result<Option<SecretString>> {
    let location_str = location.to_string();
    let content = match location {
        SecretLocation::None => return Ok(None),
        SecretLocation::Env(name) => read_env_var(&location_str, name)?,
        SecretLocation::Local(path) => {
            into_utf8(&location_str, read_local_file(&location_str, path).await?)?
        }
        SecretLocation::SecretManager(item) => into_utf8(
            &location_str,
            access_secret_version(&location_str, item).await?,
        )?,
    };
    Ok(Some(SecretString::from(content)))
}

/// 環境変数の値を読み込む。
fn read_env_var(location: &str, name: &EnvVarName) -> Result<String> {
    std::env::var(name.as_str()).map_err(|source| Error::ReadEnvVar {
        location: location.to_owned(),
        name: name.as_str().to_owned(),
        source,
    })
}

/// Secret Managerのシークレットのバージョンの内容を、バイト列として読み込む。
async fn access_secret_version(location: &str, item: &SecretManagerItem) -> Result<Vec<u8>> {
    let project = item.project().ok_or_else(|| Error::MissingProject {
        location: location.to_owned(),
    })?;
    let name = format!(
        "projects/{project}/secrets/{}/versions/{}",
        item.secret(),
        item.version()
    );
    let client = SecretManagerService::builder()
        .build()
        .await
        .map_err(|source| Error::BuildSecretManagerClient {
            location: location.to_owned(),
            source: Box::new(source),
        })?;
    let response = client
        .access_secret_version()
        .set_name(name)
        .send()
        .await
        .map_err(|source| Error::AccessSecretVersion {
            location: location.to_owned(),
            source: Box::new(source),
        })?;
    let payload = response
        .payload
        .ok_or_else(|| Error::MissingSecretPayload {
            location: location.to_owned(),
        })?;
    Ok(payload.data.to_vec())
}

#[cfg(test)]
mod tests {
    use std::io::Write as _;

    use secrecy::ExposeSecret as _;

    use super::*;

    /// `none://`を指定した場合は、Noneを返すことを確認
    #[tokio::test]
    async fn load_secret_returns_none_for_none_location() {
        let location: SecretLocation = "none://".parse().unwrap();

        let secret = load_secret(&location).await.unwrap();

        assert!(secret.is_none());
    }

    /// `env://`を指定した場合は、環境変数の値を返すことを確認
    ///
    /// 環境変数を書き換えるとunsafeが必要になるため、cargoがテストの実行時に設定する`CARGO_MANIFEST_DIR`を読む。
    #[tokio::test]
    async fn load_secret_reads_env_var() {
        let location: SecretLocation = "env://CARGO_MANIFEST_DIR".parse().unwrap();

        let secret = load_secret(&location).await.unwrap().unwrap();

        assert_eq!(secret.expose_secret(), env!("CARGO_MANIFEST_DIR"));
    }

    /// 設定されていない環境変数を指定した場合は、ReadEnvVarを返すことを確認
    #[tokio::test]
    async fn load_secret_returns_read_env_var_error_when_env_var_is_not_set() {
        let location: SecretLocation = "env://RESOURCE_LOADER_TEST_ENV_VAR_IS_NOT_SET"
            .parse()
            .unwrap();

        let err = load_secret(&location).await.unwrap_err();

        assert!(
            matches!(&err, Error::ReadEnvVar { name, source: std::env::VarError::NotPresent, .. }
                if name == "RESOURCE_LOADER_TEST_ENV_VAR_IS_NOT_SET"),
            "unexpected error: {err:?}"
        );
    }

    /// `local://`を指定した場合は、ローカルファイルの内容を、前後の改行を含めてそのまま返すことを確認
    #[tokio::test]
    async fn load_secret_reads_local_file_as_is() {
        let mut file = tempfile::NamedTempFile::new().unwrap();
        file.write_all(b"s3cret\n").unwrap();
        let location: SecretLocation = format!("local://{}", file.path().display())
            .parse()
            .unwrap();

        let secret = load_secret(&location).await.unwrap().unwrap();

        assert_eq!(secret.expose_secret(), "s3cret\n");
    }

    /// 内容がUTF-8ではないローカルファイルを指定した場合は、NotUtf8を返すことを確認
    #[tokio::test]
    async fn load_secret_returns_not_utf8_error_when_content_is_not_utf8() {
        let mut file = tempfile::NamedTempFile::new().unwrap();
        file.write_all(&[0xff, 0xfe, 0xfd]).unwrap();
        let location: SecretLocation = format!("local://{}", file.path().display())
            .parse()
            .unwrap();

        let err = load_secret(&location).await.unwrap_err();

        assert!(
            matches!(err, Error::NotUtf8 { .. }),
            "unexpected error: {err:?}"
        );
    }

    /// プロジェクトを省略したSecret Managerのロケーションを指定した場合は、
    /// Secret Managerに接続せずに、MissingProjectを返すことを確認
    #[tokio::test]
    async fn load_secret_returns_missing_project_error_without_project() {
        let location: SecretLocation = "sm://db-password/3".parse().unwrap();

        let err = load_secret(&location).await.unwrap_err();

        assert!(
            matches!(&err, Error::MissingProject { location } if location == "sm://db-password/3"),
            "unexpected error: {err:?}"
        );
    }
}
