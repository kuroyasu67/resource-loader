//! 結果とエラー型

use std::path::PathBuf;

/// Google Cloudのクライアントが返すエラーを保持する型
///
/// 依存クレートのエラーの型を公開するAPIに含めると、その依存クレートの互換性を壊す更新が、
/// このクレートの互換性を壊す変更になる。
/// したがって、Google Cloudのクライアントのエラーは、この型に変換して保持する。
pub type BoxError = Box<dyn std::error::Error + Send + Sync + 'static>;

/// 結果の型
pub type Result<T, E = Error> = std::result::Result<T, E>;

/// エラー型
///
/// どのバリアントも、原因を特定できるように、読み込もうとしたロケーションを正規化した文字列を`location`に保持する。
/// 原因となったエラーがある場合は、[`std::error::Error::source`]で取得できる。
///
/// ```
/// use resource_loader::{Error, resource_locator::SecretLocation};
///
/// # #[tokio::main(flavor = "current_thread")]
/// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let location: SecretLocation = "sm://db-password/3".parse()?;
/// let Err(err) = resource_loader::load_secret(&location).await else {
///     unreachable!()
/// };
/// assert!(matches!(err, Error::MissingProject { .. }));
/// assert_eq!(
///     err.to_string(),
///     "secret manager location `sm://db-password/3` has no project (expected `sm://<project>/<secret>/<version>`)",
/// );
/// # Ok(())
/// # }
/// ```
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// ローカルファイルを読み込めない
    #[error("failed to read local file `{}` for `{location}`", path.display())]
    ReadLocalFile {
        /// 読み込もうとしたロケーション
        location: String,
        /// 読み込もうとしたファイルのパス
        path: PathBuf,
        /// 原因
        #[source]
        source: std::io::Error,
    },

    /// Cloud Storageのクライアントを構築できない
    #[error("failed to build the cloud storage client for `{location}`")]
    BuildCloudStorageClient {
        /// 読み込もうとしたロケーション
        location: String,
        /// 原因
        #[source]
        source: BoxError,
    },

    /// Cloud Storageのオブジェクトを読み込めない
    #[error("failed to read the cloud storage object for `{location}`")]
    ReadCloudStorageObject {
        /// 読み込もうとしたロケーション
        location: String,
        /// 原因
        #[source]
        source: BoxError,
    },

    /// 環境変数を読み込めない（設定されていない、または値がUnicodeではない）
    #[error("failed to read environment variable `{name}` for `{location}`")]
    ReadEnvVar {
        /// 読み込もうとしたロケーション
        location: String,
        /// 環境変数の名前
        name: String,
        /// 原因
        #[source]
        source: std::env::VarError,
    },

    /// Secret Managerのロケーションに、プロジェクトが指定されていない
    #[error(
        "secret manager location `{location}` has no project (expected `sm://<project>/<secret>/<version>`)"
    )]
    MissingProject {
        /// 読み込もうとしたロケーション
        location: String,
    },

    /// Secret Managerのクライアントを構築できない
    #[error("failed to build the secret manager client for `{location}`")]
    BuildSecretManagerClient {
        /// 読み込もうとしたロケーション
        location: String,
        /// 原因
        #[source]
        source: BoxError,
    },

    /// Secret Managerのシークレットのバージョンを取得できない
    #[error("failed to access the secret manager secret version for `{location}`")]
    AccessSecretVersion {
        /// 読み込もうとしたロケーション
        location: String,
        /// 原因
        #[source]
        source: BoxError,
    },

    /// Secret Managerのシークレットのバージョンに、内容（ペイロード）がない
    #[error("secret manager secret version for `{location}` has no payload")]
    MissingSecretPayload {
        /// 読み込もうとしたロケーション
        location: String,
    },

    /// 読み込んだ内容がUTF-8ではない
    #[error("content of `{location}` is not valid UTF-8")]
    NotUtf8 {
        /// 読み込もうとしたロケーション
        location: String,
        /// 原因
        #[source]
        source: std::string::FromUtf8Error,
    },
}
