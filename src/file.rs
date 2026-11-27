//! ファイルの読み込み

use google_cloud_storage::client::Storage;
use resource_locator::{CloudStorageItem, FileLocation};

use crate::read::{into_utf8, read_local_file};
use crate::{Error, Result};

/// ファイルロケーションが示すファイルの内容を、UTF-8の文字列として読み込む。
///
/// | ロケーション | 読み込む場所 |
/// | --- | --- |
/// | `local://<path>` | ローカルファイル |
/// | `gs://<bucket>/<object-path>` | Cloud Storageのオブジェクト |
///
/// Cloud Storageのオブジェクトを読み込む場合、認証にはアプリケーションのデフォルト認証情報（ADC）を使う。
/// 呼び出すたびにCloud Storageのクライアントを構築するため、起動時に設定ファイルを読み込むなど、
/// 呼び出す回数が少ない用途を想定する。
///
/// ```no_run
/// use resource_loader::resource_locator::FileLocation;
///
/// # #[tokio::main(flavor = "current_thread")]
/// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let location: FileLocation = "gs://my-bucket/app/settings.yaml".parse()?;
/// let content = resource_loader::load_file(&location).await?;
/// # Ok(())
/// # }
/// ```
///
/// # Errors
///
/// 次の場合は、エラーを返す。
///
/// - ローカルファイルを読み込めない場合（[`Error::ReadLocalFile`]）
/// - Cloud Storageのクライアントを構築できない場合（[`Error::BuildCloudStorageClient`]）
/// - Cloud Storageのオブジェクトを読み込めない場合（[`Error::ReadCloudStorageObject`]）
/// - 内容がUTF-8ではない場合（[`Error::NotUtf8`]）
pub async fn load_file(location: &FileLocation) -> Result<String> {
    let location_str = location.to_string();
    let content = match location {
        FileLocation::Local(path) => read_local_file(&location_str, path).await?,
        FileLocation::CloudStorage(item) => read_cloud_storage_object(&location_str, item).await?,
    };
    into_utf8(&location_str, content)
}

/// Cloud Storageのオブジェクトの内容を、バイト列として読み込む。
async fn read_cloud_storage_object(location: &str, item: &CloudStorageItem) -> Result<Vec<u8>> {
    let client =
        Storage::builder()
            .build()
            .await
            .map_err(|source| Error::BuildCloudStorageClient {
                location: location.to_owned(),
                source: Box::new(source),
            })?;
    let read_error = |source| Error::ReadCloudStorageObject {
        location: location.to_owned(),
        source: Box::new(source),
    };
    // バケットは、プロジェクトを`_`としたリソース名で指定する。バケット名は、全プロジェクトで一意である。
    let mut response = client
        .read_object(format!("projects/_/buckets/{}", item.bucket()), item.path())
        .send()
        .await
        .map_err(read_error)?;
    let mut content = Vec::new();
    while let Some(chunk) = response.next().await {
        content.extend_from_slice(&chunk.map_err(read_error)?);
    }
    Ok(content)
}

#[cfg(test)]
mod tests {
    use std::io::Write as _;

    use super::*;

    /// ローカルファイルの内容を、文字列として読み込むことを確認
    #[tokio::test]
    async fn load_file_reads_local_file() {
        let mut file = tempfile::NamedTempFile::new().unwrap();
        file.write_all("key: 値\n".as_bytes()).unwrap();
        let location: FileLocation = format!("local://{}", file.path().display())
            .parse()
            .unwrap();

        let content = load_file(&location).await.unwrap();

        assert_eq!(content, "key: 値\n");
    }

    /// 存在しないローカルファイルを指定した場合は、ReadLocalFileを返すことを確認
    #[tokio::test]
    async fn load_file_returns_read_local_file_error_when_file_does_not_exist() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("missing.yaml");
        let location: FileLocation = format!("local://{}", path.display()).parse().unwrap();

        let err = load_file(&location).await.unwrap_err();

        assert!(
            matches!(&err, Error::ReadLocalFile { path: actual, source, .. }
                if *actual == path && source.kind() == std::io::ErrorKind::NotFound),
            "unexpected error: {err:?}"
        );
    }

    /// 内容がUTF-8ではないローカルファイルを指定した場合は、NotUtf8を返すことを確認
    #[tokio::test]
    async fn load_file_returns_not_utf8_error_when_content_is_not_utf8() {
        let mut file = tempfile::NamedTempFile::new().unwrap();
        file.write_all(&[0xff, 0xfe, 0xfd]).unwrap();
        let location: FileLocation = format!("local://{}", file.path().display())
            .parse()
            .unwrap();

        let err = load_file(&location).await.unwrap_err();

        assert!(
            matches!(err, Error::NotUtf8 { .. }),
            "unexpected error: {err:?}"
        );
    }
}
