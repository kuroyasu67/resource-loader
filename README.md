# resource-loader

[resource-locator](https://github.com/kuroyasu67/resource-locator)で解析した「リソースの場所」から、ファイルとシークレットの内容を読み込むRustクレートです。

- ファイル: ローカルファイル、またはCloud Storageのオブジェクトを、UTF-8の文字列として読み込みます。
- シークレット: 環境変数、ローカルファイル、またはSecret Managerのシークレットを読み込みます。`none://`の場合は読み込みません。

## 使い方

`Cargo.toml`に追加します。
`rev`には、使うコミットのハッシュを指定します。

```toml
[dependencies]
resource-loader = { git = "https://github.com/kuroyasu67/resource-loader", rev = "<コミットのハッシュ>" }
```

`FileLocation`と`SecretLocation`を設定ファイルからデシリアライズする場合は、`serde`フィーチャーを有効にします。

```toml
[dependencies]
resource-loader = { git = "https://github.com/kuroyasu67/resource-loader", rev = "<コミットのハッシュ>", features = ["serde"] }
```

`resource-locator`には直接依存せず、このクレートが再公開する`resource_loader::resource_locator`を使ってください。
`resource-locator`はGitのリポジトリからコミットのハッシュで取得しているため、このクレートと異なるコミットの`resource-locator`に依存すると、Cargoは2つを別のクレートとして扱い、`FileLocation`や`SecretLocation`の型が一致しなくなります。
同じ理由で、`SecretString`も、このクレートが再公開する`resource_loader::secrecy`を使ってください。

```rust
use resource_loader::resource_locator::{FileLocation, SecretLocation};
use resource_loader::secrecy::ExposeSecret as _;

async fn run() -> Result<(), Box<dyn std::error::Error>> {
    let settings: FileLocation = "gs://my-bucket/app/settings.yaml".parse()?;
    let content = resource_loader::load_file(&settings).await?;

    let password: SecretLocation = "sm://my-project/db-password/latest".parse()?;
    if let Some(password) = resource_loader::load_secret(&password).await? {
        let _ = password.expose_secret();
    }
    Ok(())
}
```

## 読み込む場所

### ファイル（`load_file`）

| ロケーション | 読み込む場所 |
| --- | --- |
| `local://<path>` | ローカルファイル |
| `gs://<bucket>/<object-path>` | Cloud Storageのオブジェクト |

内容は、UTF-8の文字列として返します。

### シークレット（`load_secret`）

| ロケーション | 読み込む場所 |
| --- | --- |
| `none://` | 読み込まずに、`None`を返します |
| `env://<name>` | 環境変数 |
| `local://<path>` | ローカルファイル |
| `sm://<project>/<secret>/<version>`など | Secret Managerのシークレットのバージョン |

- 内容は、ログなどに誤って出力しないように、`SecretString`で返します。内容の前後の空白や改行は、取り除きません。
- Secret Managerのシークレットを読み込む場合は、ロケーションにプロジェクトを指定する必要があります。プロジェクトを省略したロケーション（例: `sm://<secret>/<version>`）は、エラーになります。

### 共通の動作

- ローカルファイルは、`tokio::fs`で非同期に読み込みます。
- Cloud StorageとSecret Managerの認証には、アプリケーションのデフォルト認証情報（ADC）を使います。
- 呼び出すたびにCloud StorageやSecret Managerのクライアントを構築するため、起動時に設定ファイルや認証情報を読み込むなど、呼び出す回数が少ない用途を想定しています。

## エラー

読み込みに失敗すると`resource_loader::Error`を返します。原因ごとにバリアントが分かれており、どのバリアントも、読み込もうとしたロケーションを正規化した文字列を`location`に保持します。
原因となったエラーがある場合は、`std::error::Error::source`で取得できます。

| バリアント | 原因 |
| --- | --- |
| `ReadLocalFile` | ローカルファイルを読み込めない |
| `BuildCloudStorageClient` | Cloud Storageのクライアントを構築できない |
| `ReadCloudStorageObject` | Cloud Storageのオブジェクトを読み込めない |
| `ReadEnvVar` | 環境変数が設定されていない、または値がUnicodeではない |
| `MissingProject` | Secret Managerのロケーションに、プロジェクトが指定されていない |
| `BuildSecretManagerClient` | Secret Managerのクライアントを構築できない |
| `AccessSecretVersion` | Secret Managerのシークレットのバージョンを取得できない |
| `MissingSecretPayload` | Secret Managerのシークレットのバージョンに、内容がない |
| `NotUtf8` | 読み込んだ内容がUTF-8ではない |

Google Cloudのクライアントのエラーは、依存クレートの型を公開しないように、`BoxError`（`Box<dyn std::error::Error + Send + Sync>`）に変換して保持します。
`Error`には`#[non_exhaustive]`が付いているため、`match`するときはワイルドカード（`_`）の腕が必要です。

## 動作環境

Rust 1.91以降（`Cargo.toml`の`rust-version`）

## 開発

ブランチとリリース、Rustの版、リンター、Gitフック、テスト、CI、依存関係の自動更新およびクレートの版の指定の方針は、[開発ツール](docs/development-tools.md)に記述しています。

## 依存関係の更新

依存関係の更新には[Dependabot](https://docs.github.com/ja/code-security/dependabot)を使っています。
設定は`.github/dependabot.yml`にあります。

### 更新の対象とタイミング

| 対象 | 内容 |
| --- | --- |
| `cargo` | `Cargo.toml`と`Cargo.lock`の依存クレート。間接的な依存も更新する |
| `github-actions` | `.github/workflows/`で使うAction |
| `rust-toolchain` | `rust-toolchain.toml`のRustの版。`Cargo.toml`の`rust-version`（MSRV）は更新しない |
| `pre-commit` | `.pre-commit-config.yaml`のGitフックの版 |

Dependabotは、`cargo`と`rust-toolchain`では日本時間の毎週月曜日0時に、`github-actions`と`pre-commit`では日本時間の毎月1日0時に新しいバージョンを確認し、更新があればPRを作成します。
`github-actions`と`pre-commit`は、本番環境に配置されず、更新をCIの実行そのもので検査するため、月1回の確認としています。
脆弱性のある依存が見つかった場合は、定期の確認を待たずにセキュリティ更新のPRを作成します。
公開の直後に取り下げられた版や、乗っ取られて公開された版を取り込まないよう、バージョン更新では、公開から7日を経過した版のみを取り込みます（セキュリティ更新には適用されません）。

PRは次の単位でまとめて作成されます。

| 種類 | PRの単位 |
| --- | --- |
| クレートのminorおよびpatch更新 | 1つのPRにまとめる |
| クレートのmajor更新（0.x系では`0.28`から`0.29`のような更新を含む） | 1つのPRにまとめる |
| Actionの更新（major更新を含む） | 1つのPRにまとめる |
| Gitフックの更新（major更新を含む） | 1つのPRにまとめる |
| セキュリティ更新 | `cargo`、`github-actions`および`pre-commit`のそれぞれで1つのPRにまとめる |

Dependabotは、0.x系のクレートの`0.28`から`0.29`のような更新をmajor更新として扱います。
0.x系のクレートは多いため、major更新をクレートごとのPRにすると、PRの数が増えます。
したがって、major更新も1つのPRにまとめています。

セキュリティ更新のPRを作成するには、リポジトリのSettings → Advanced Securityで次の設定を有効にする必要があります。

- Dependency graph
- Dependabot alerts
- Dependabot security updates

### PRへの対応

Dependabotが作成したPRには、次の手順で対応します。

1. CIのジョブがすべて成功していることを確認します。
2. PRの説明にあるリリースノートや変更履歴で、互換性のない変更（Breaking、Changedなど）がないかを確認します。
3. 互換性のない変更がある場合は、このリポジトリで使っている機能に影響するかを確認します。`dev-dependencies`のクレートは、このクレートの利用者には影響しません。
4. 問題がなければマージします。
5. マージ後、ローカルの`main`を最新にします。

CIが失敗した場合や、互換性のない変更に合わせてコードの修正が必要な場合は、PRのブランチで修正してからマージします。
まとめたPRで一部の依存の更新をすぐに取り込めない場合は、その依存の更新を`.github/dependabot.yml`の`ignore`に加え、理由をコメントに記述します。
Dependabotは、設定の変更を検出すると、その依存を除いてPRを作り直します。
作り直されない場合は、PRに`@dependabot recreate`とコメントします。
取り込める状態になったら、`ignore`から除きます。

`@dependabot ignore`のコメントでも更新を除外できますが、除外の条件と理由が`.github/dependabot.yml`に残りません。
したがって、`@dependabot ignore`のコメントは使いません。

PRがコンフリクトした場合は、`@dependabot rebase`とコメントするとDependabotがリベースします。
