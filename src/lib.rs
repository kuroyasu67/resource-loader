//! [`resource_locator`]で解析したリソースの位置から、ファイルとシークレットの内容を読み込むクレート
//!
//! - ファイルは、[`load_file`]で、[`FileLocation`]が示す場所（`local://`、`gs://`）から読み込む。
//! - シークレットは、[`load_secret`]で、[`SecretLocation`]が示す場所（`none://`、`env://`、`local://`、`sm://`）から読み込む。
//!
//! Cloud StorageとSecret Managerの認証には、アプリケーションのデフォルト認証情報（ADC）を使う。
//!
//! ```no_run
//! use resource_loader::resource_locator::{FileLocation, SecretLocation};
//! use resource_loader::secrecy::ExposeSecret as _;
//!
//! # #[tokio::main(flavor = "current_thread")]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let settings: FileLocation = "gs://my-bucket/app/settings.yaml".parse()?;
//! let content = resource_loader::load_file(&settings).await?;
//!
//! let password: SecretLocation = "sm://my-project/db-password/latest".parse()?;
//! if let Some(password) = resource_loader::load_secret(&password).await? {
//!     let _ = password.expose_secret();
//! }
//! # Ok(())
//! # }
//! ```
//!
//! # 依存するクレートの再公開
//!
//! [`resource_locator`]と[`secrecy`]は、このクレートの公開するAPIの型に含まれるため、再公開する。
//! 利用者は、これらを`resource_loader::resource_locator`と`resource_loader::secrecy`として使う。
//!
//! 特に、[`resource_locator`]は、Gitのリポジトリからコミットのハッシュで取得している。
//! 利用者が、このクレートと異なるコミットの`resource-locator`に依存すると、Cargoは2つを別のクレートとして扱い、
//! [`FileLocation`]や[`SecretLocation`]の型が一致しなくなる。
//! したがって、利用者は`resource-locator`に直接依存せず、再公開した`resource_loader::resource_locator`を使う。
//! `FileLocation`と`SecretLocation`に`serde::Deserialize`を実装する場合は、このクレートの`serde`フィーチャーを有効にする。

mod error;
mod file;
mod read;
mod secret;

pub use error::{BoxError, Error, Result};
pub use file::load_file;
pub use resource_locator::{self, FileLocation, SecretLocation};
pub use secrecy::{self, SecretString};
pub use secret::load_secret;
