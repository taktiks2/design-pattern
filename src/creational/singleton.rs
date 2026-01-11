use std::sync::OnceLock;

/// シングルトンパターンの例: アプリケーション設定管理システム
///
/// GoFのシングルトンパターンでは、クラスのインスタンスが
/// プログラム全体で唯一であることを保証します。
///
/// アプリケーション設定は、以下の理由からシングルトンパターンの
/// 典型的なユースケースです：
///
/// 1. **グローバルアクセス**: どのモジュールからも設定にアクセスできる必要がある
/// 2. **一貫性**: 同じ設定値をプログラム全体で共有する必要がある
/// 3. **初期化コスト**: 設定ファイルの読み込みは1度だけ行うべき
/// 4. **メモリ効率**: 設定を複数のインスタンスで持つ必要がない
///
/// ## Singleton パターンの価値
///
/// ### 1. インスタンスが唯一であることを保証できる
/// - **問題**: 複数のインスタンスが存在すると、状態の不整合が起きやすい
/// - **解決**: Singleton パターンなら、プログラム全体で1つのインスタンスのみ
/// - **メリット**: どこからアクセスしても同じインスタンス、同じ状態が保証される
///
/// ### 2. グローバルなアクセスポイントを提供できる
/// - どのモジュールからでも `AppConfig::instance()` でアクセス可能
/// - インスタンスを引数で渡し回す必要がない
/// - 例: 設定値をあらゆる場所で参照する場合に便利
///
/// ### 3. 遅延初期化（Lazy Initialization）ができる
/// - インスタンスは最初にアクセスされたときに作成される
/// - アプリケーション起動時の初期化コストを削減できる
/// - 使われない可能性があるリソースは、実際に必要になるまで作成されない
///
/// ### 4. 実世界での具体例
///
/// #### ケース1: アプリケーション設定（この実装）
/// ```text
/// 問題: アプリ全体で同じ設定値を使いたいが、設定ファイルの読み込みは
///       1回だけにしたい
///
/// Singleton を使用:
///   // どのモジュールからでもアクセス可能
///   let config = AppConfig::instance();
///   let db_url = config.database_url();
///   let max_conn = config.max_connections();
///
/// メリット:
///   - 設定ファイルの読み込みは1回だけ
///   - プログラム全体で同じ設定値が保証される
///   - 設定を引数で渡し回す必要がない
/// ```
///
/// #### ケース2: ロガー（Logger）
/// ```text
/// 問題: ログ出力は様々な場所から呼ばれるが、ログファイルへの
///       書き込みは1つのインスタンスで管理したい
///
/// Singleton を使用:
///   let logger = Logger::instance();
///   logger.log("エラーが発生しました");
///
/// メリット:
///   - ファイルハンドルを1つだけ保持（リソース効率）
///   - ログの出力順序が保証される
///   - どこからでもログ出力できる
/// ```
///
/// #### ケース3: データベース接続プール
/// ```text
/// 問題: データベース接続は数に制限があり、プログラム全体で
///       共有する必要がある
///
/// Singleton を使用:
///   let pool = DatabasePool::instance();
///   let connection = pool.get_connection();
///
/// メリット:
///   - 接続数を制限できる（1つのプールで管理）
///   - 接続の再利用が容易
///   - どのモジュールからでもプールにアクセスできる
/// ```
///
/// #### ケース4: キャッシュマネージャー
/// ```text
/// 問題: アプリ全体でキャッシュを共有したいが、複数のキャッシュ
///       インスタンスがあると無駄
///
/// Singleton を使用:
///   let cache = CacheManager::instance();
///   cache.set("key", value);
///   let value = cache.get("key");
///
/// メリット:
///   - メモリ使用量の削減（1つのキャッシュのみ）
///   - キャッシュヒット率の向上
///   - 一貫したキャッシュ状態が保証される
/// ```
///
/// ### Singleton パターンの注意点
///
/// #### アンチパターン: グローバル変数としての乱用
/// Singleton パターンは「グローバル状態」を作るため、以下の問題を引き起こしやすい：
///
/// 1. **テストが困難**: 状態がテスト間で共有され、テストの独立性が失われる
/// 2. **暗黙的な依存**: どのモジュールからでもアクセスできるため、依存関係が不明確
/// 3. **並行処理の複雑性**: 可変な Singleton は Mutex などのロックが必要
///
/// #### ベストプラクティス: 不変（Immutable）にする
/// このプロジェクトの実装では、Singleton を **不変** にしている：
/// - 設定値は起動時に決定され、実行中は変更されない
/// - `set_xxx()` のような可変メソッドは提供しない
/// - これにより、並行処理でも安全に使える
///
/// #### Singleton を避けるべき場合
/// 以下の場合は、Singleton ではなく他のパターンを検討すべき：
///
/// - **可変な状態が必要**: 依存性注入（DI）を使う
/// - **テストで差し替えたい**: トレイトとDIを使う
/// - **複数インスタンスが必要になる可能性**: Factory パターンを使う
///
/// ### まとめ: Singleton パターンがないと困ること
/// - 同じリソース（設定、ログ、接続プールなど）の複数インスタンスが作られる
/// - リソースの無駄遣い（メモリ、ファイルハンドル、接続数など）
/// - 状態の不整合が起きやすい（異なるインスタンスが異なる状態を持つ）
/// - インスタンスを引数で渡し回す必要がある（コードが煩雑）
///
/// ### まとめ: Singleton パターンがあると嬉しいこと
/// - インスタンスが唯一であることが保証される（一貫性）
/// - グローバルなアクセスポイントで、どこからでも簡単にアクセスできる
/// - リソースを効率的に管理できる（1つのインスタンスのみ）
/// - 遅延初期化で、起動コストを削減できる
/// - 不変にすれば、スレッドセーフで安全に使える
///
/// ## SOLID原則との関係
/// - **単一責任原則 (SRP)**: Singleton は「唯一性の保証」という責任を持つ
/// - **開放閉鎖原則 (OCP)**: 直接関連しないが、設定の追加は可能
/// - **リスコフの置換原則 (LSP)**: 直接関連しない（サブクラス化を想定しない）
/// - **インターフェース分離原則 (ISP)**: 必要なメソッドのみを提供すべき
/// - **依存性逆転原則 (DIP)**: Singleton は DIP に反する可能性がある（グローバル依存）
///   → トレイト化して依存性注入と組み合わせることで改善可能
///
/// アプリケーションの環境（開発/本番）
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Environment {
    Development,
    Production,
}

/// シングルトンパターンを実装したアプリケーション設定マネージャー
///
/// このクラスはアプリケーション全体で1つのインスタンスのみを持ちます。
///
/// # 不変シングルトンのベストプラクティス
///
/// シングルトンパターンでは、インスタンスを**不変**にすることが推奨されます。
/// 理由は以下の通りです：
///
/// - **予測可能性**: プログラムのどこからでも状態を変更できると、副作用が予測困難
/// - **デバッグ容易性**: 「誰が、いつ、状態を変えたのか」の追跡が困難
/// - **テスト容易性**: 各テストが同じシングルトンを共有すると、テスト間で影響が出る
/// - **並行処理の複雑性**: 可変にするとMutexなどのロック機構が必要になる
///
/// 可変な状態が必要な場合は、シングルトンではなく以下のパターンを検討すべきです：
/// - ファクトリーパターン: インスタンスを生成して返す
/// - 依存性注入（DI）: 必要な場所に明示的にインスタンスを渡す
///
/// # 実用例
///
/// ```text
/// use design_patterns::singleton::AppConfig;
///
/// let config = AppConfig::instance();
/// println!("アプリ名: {}", config.app_name());
/// println!("バージョン: {}", config.version());
/// ```
pub struct AppConfig {
    app_name: String,
    version: String,
    max_connections: u32,
    debug_mode: bool,
    environment: Environment,
}

impl AppConfig {
    /// プライベートコンストラクタ
    /// 外部から直接インスタンス化できないようにする
    fn new() -> Self {
        println!("AppConfigのインスタンスを生成しました");
        Self {
            app_name: "Rustアプリケーション".to_string(),
            version: "1.0.0".to_string(),
            max_connections: 100,
            debug_mode: true,
            environment: Environment::Development,
        }
    }

    /// シングルトンインスタンスへのアクセスメソッド
    ///
    /// # Examples
    ///
    /// ```text
    /// use design_patterns::singleton::AppConfig;
    ///
    /// let config = AppConfig::instance();
    /// assert_eq!(config.app_name(), "Rustアプリケーション");
    /// ```
    pub fn instance() -> &'static AppConfig {
        // staticとconstの違い:
        // - const: コンパイル時にインライン展開され、使用箇所ごとにコピーが埋め込まれる
        // - static: プログラムのメモリ上に固定のアドレスを持ち、プログラム全体で1つの実体のみ
        //
        // シングルトンパターンでは「プログラム全体で1つのインスタンスを共有する」必要があるため、
        // constではなくstaticを使用する。constだと毎回新しいインスタンスがコピーされてしまう。
        //
        // また、staticは固定のメモリアドレスを持つため、&'static参照を返すことができる。
        static INSTANCE: OnceLock<AppConfig> = OnceLock::new();
        INSTANCE.get_or_init(AppConfig::new)
    }

    /// アプリケーション名を取得
    pub fn app_name(&self) -> &str {
        &self.app_name
    }

    /// バージョンを取得
    pub fn version(&self) -> &str {
        &self.version
    }

    /// 最大接続数を取得
    pub fn max_connections(&self) -> u32 {
        self.max_connections
    }

    /// デバッグモードかどうかを取得
    pub fn is_debug_mode(&self) -> bool {
        self.debug_mode
    }

    /// 環境（開発/本番）を取得
    pub fn environment(&self) -> Environment {
        self.environment
    }

    /// 設定情報を表示
    pub fn show_config(&self) {
        println!("=== アプリケーション設定 ===");
        println!("  アプリ名: {}", self.app_name);
        println!("  バージョン: {}", self.version);
        println!("  最大接続数: {}", self.max_connections);
        println!(
            "  デバッグモード: {}",
            if self.debug_mode { "ON" } else { "OFF" }
        );
        println!("  環境: {:?}", self.environment);
    }

    // NOTE: set_debug_modeのような可変メソッドは意図的に実装していません
    //
    // シングルトンパターンでは不変性を保つことがベストプラクティスです。
    // グローバルな可変状態は以下の問題を引き起こします：
    //
    // 1. 予測困難な副作用（どこからでも状態を変更できる）
    // 2. デバッグの困難さ（状態変更の追跡が困難）
    // 3. テストの困難さ（テスト間で状態が共有される）
    // 4. 並行処理の複雑性（Mutexなどのロック機構が必要）
    //
    // 可変な状態が必要な場合は、シングルトンではなく以下のパターンを検討してください：
    // - ファクトリーパターン: `create_config()`でインスタンスを生成
    // - 依存性注入: 必要な箇所に`AppConfig`を明示的に渡す
    // - ビルダーパターン: 設定値をカスタマイズして新しいインスタンスを生成
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_singleton_same_instance() {
        // 同じインスタンスであることを確認
        let config1 = AppConfig::instance();
        let config2 = AppConfig::instance();

        // ポインタアドレスが同じであることを確認
        assert_eq!(
            config1 as *const AppConfig, config2 as *const AppConfig,
            "両方のインスタンスは同じオブジェクトを指すべき"
        );
    }

    #[test]
    fn test_app_name() {
        let config = AppConfig::instance();
        assert_eq!(config.app_name(), "Rustアプリケーション");
    }

    #[test]
    fn test_version() {
        let config = AppConfig::instance();
        assert_eq!(config.version(), "1.0.0");
    }

    #[test]
    fn test_max_connections() {
        let config = AppConfig::instance();
        assert_eq!(config.max_connections(), 100);
    }

    #[test]
    fn test_debug_mode() {
        let config = AppConfig::instance();
        assert!(config.is_debug_mode());
    }

    #[test]
    fn test_environment() {
        let config = AppConfig::instance();
        assert_eq!(config.environment(), Environment::Development);
    }

    #[test]
    fn test_show_config() {
        // パニックしないことを確認
        let config = AppConfig::instance();
        config.show_config();
    }
}
