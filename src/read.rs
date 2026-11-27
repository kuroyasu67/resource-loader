//! ファイルとシークレットで共通する読み込みの処理

use std::path::Path;

use crate::{Error, Result};

/// ローカルファイルの内容を、バイト列として読み込む。
///
/// `location`は、エラーに含める、読み込もうとしたロケーションを正規化した文字列である。
pub(crate) async fn read_local_file(location: &str, path: &Path) -> Result<Vec<u8>> {
    tokio::fs::read(path)
        .await
        .map_err(|source| Error::ReadLocalFile {
            location: location.to_owned(),
            path: path.to_path_buf(),
            source,
        })
}

/// 読み込んだバイト列を、UTF-8の文字列に変換する。
///
/// `location`は、エラーに含める、読み込もうとしたロケーションを正規化した文字列である。
pub(crate) fn into_utf8(location: &str, content: Vec<u8>) -> Result<String> {
    String::from_utf8(content).map_err(|source| Error::NotUtf8 {
        location: location.to_owned(),
        source,
    })
}
