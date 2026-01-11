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
/// ```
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
    /// ```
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
        assert_eq!(config.is_debug_mode(), true);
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
