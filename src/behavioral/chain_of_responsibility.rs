//! Chain of Responsibilityパターン
//!
//! 複数のオブジェクトにリクエストを処理するチャンスを与え、チェーン状に伝播させるパターン
//!
//! ## Chain of Responsibilityパターンの価値
//!
//! ### 1. リクエストの送信者と受信者を分離
//! - 送信者は誰が処理するか知る必要がない
//! - 処理者の追加・削除が容易
//!
//! ### 2. 動的な責任の割り当て
//! - 実行時にチェーンを構築・変更可能
//! - 処理の優先順位を柔軟に設定
//!
//! ### 3. 実世界での具体例
//!
//! #### ケース1: サポートシステム
//! ```text
//! 問題: レベル1→レベル2→マネージャーの順で問題をエスカレーション
//!
//! Chain of Responsibility を使用:
//!   - Level1Support: 簡単な問題を処理
//!   - Level2Support: 中程度の問題を処理
//!   - ManagerSupport: 複雑な問題を処理
//!
//! → 各レベルが処理できない場合、次のレベルに自動転送
//! ```
//!
//! ## SOLID原則との関係
//! - **単一責任原則 (SRP)**: 各ハンドラーは1つのレベルの処理のみ担当
//! - **開放閉鎖原則 (OCP)**: 新しいハンドラーを追加してもチェーンは変更不要

/// サポートリクエスト
pub struct Request {
    description: String,
    priority: u8, // 1: 低, 2: 中, 3: 高
}

impl Request {
    pub fn new(description: String, priority: u8) -> Self {
        Request {
            description,
            priority,
        }
    }

    pub fn description(&self) -> &str {
        &self.description
    }

    pub fn priority(&self) -> u8 {
        self.priority
    }
}

/// サポートハンドラーのトレイト
pub trait SupportHandler {
    fn handle(&self, request: Request) -> String;
    fn set_next(&mut self, next: Box<dyn SupportHandler>);
}

/// レベル1サポート
pub struct Level1Support {
    next: Option<Box<dyn SupportHandler>>,
}

impl Default for Level1Support {
    fn default() -> Self {
        Self::new()
    }
}

impl Level1Support {
    pub fn new() -> Self {
        Level1Support { next: None }
    }
}

impl SupportHandler for Level1Support {
    fn handle(&self, request: Request) -> String {
        if request.priority() == 1 {
            format!("レベル1サポートが対応: {}", request.description())
        } else if let Some(ref next) = self.next {
            next.handle(request)
        } else {
            format!("処理できません: {}", request.description())
        }
    }

    fn set_next(&mut self, next: Box<dyn SupportHandler>) {
        self.next = Some(next);
    }
}

/// レベル2サポート
pub struct Level2Support {
    next: Option<Box<dyn SupportHandler>>,
}

impl Default for Level2Support {
    fn default() -> Self {
        Self::new()
    }
}

impl Level2Support {
    pub fn new() -> Self {
        Level2Support { next: None }
    }
}

impl SupportHandler for Level2Support {
    fn handle(&self, request: Request) -> String {
        if request.priority() == 2 {
            format!("レベル2サポートが対応: {}", request.description())
        } else if let Some(ref next) = self.next {
            next.handle(request)
        } else {
            format!("処理できません: {}", request.description())
        }
    }

    fn set_next(&mut self, next: Box<dyn SupportHandler>) {
        self.next = Some(next);
    }
}

/// マネージャーサポート
pub struct ManagerSupport {
    next: Option<Box<dyn SupportHandler>>,
}

impl Default for ManagerSupport {
    fn default() -> Self {
        Self::new()
    }
}

impl ManagerSupport {
    pub fn new() -> Self {
        ManagerSupport { next: None }
    }
}

impl SupportHandler for ManagerSupport {
    fn handle(&self, request: Request) -> String {
        if request.priority() == 3 {
            format!("マネージャーが対応: {}", request.description())
        } else if let Some(ref next) = self.next {
            next.handle(request)
        } else {
            format!("対応不可: {}", request.description())
        }
    }

    fn set_next(&mut self, next: Box<dyn SupportHandler>) {
        self.next = Some(next);
    }
}

/// ログレベル
#[derive(Debug, PartialEq, PartialOrd)]
pub enum LogLevel {
    Info = 1,
    Warning = 2,
    Error = 3,
}

/// ロガーのトレイト
pub trait Logger {
    fn log(&self, message: String, level: LogLevel) -> String;
    fn set_next(&mut self, next: Box<dyn Logger>);
}

/// INFOロガー
pub struct InfoLogger {
    next: Option<Box<dyn Logger>>,
}

impl Default for InfoLogger {
    fn default() -> Self {
        Self::new()
    }
}

impl InfoLogger {
    pub fn new() -> Self {
        InfoLogger { next: None }
    }
}

impl Logger for InfoLogger {
    fn log(&self, message: String, level: LogLevel) -> String {
        let result = if level >= LogLevel::Info {
            format!("INFO: {}", message)
        } else {
            String::new()
        };

        if let Some(ref next) = self.next {
            let next_result = next.log(message, level);
            if !next_result.is_empty() {
                return next_result;
            }
        }

        result
    }

    fn set_next(&mut self, next: Box<dyn Logger>) {
        self.next = Some(next);
    }
}

/// WARNINGロガー
pub struct WarningLogger {
    next: Option<Box<dyn Logger>>,
}

impl Default for WarningLogger {
    fn default() -> Self {
        Self::new()
    }
}

impl WarningLogger {
    pub fn new() -> Self {
        WarningLogger { next: None }
    }
}

impl Logger for WarningLogger {
    fn log(&self, message: String, level: LogLevel) -> String {
        let result = if level >= LogLevel::Warning {
            format!("WARNING: {}", message)
        } else {
            String::new()
        };

        if let Some(ref next) = self.next {
            let next_result = next.log(message, level);
            if !next_result.is_empty() {
                return next_result;
            }
        }

        result
    }

    fn set_next(&mut self, next: Box<dyn Logger>) {
        self.next = Some(next);
    }
}

/// ERRORロガー
pub struct ErrorLogger;

impl Default for ErrorLogger {
    fn default() -> Self {
        Self::new()
    }
}

impl ErrorLogger {
    pub fn new() -> Self {
        ErrorLogger
    }
}

impl Logger for ErrorLogger {
    fn log(&self, message: String, level: LogLevel) -> String {
        if level >= LogLevel::Error {
            format!("ERROR: {}", message)
        } else {
            String::new()
        }
    }

    fn set_next(&mut self, _next: Box<dyn Logger>) {
        // ErrorLoggerは最後のハンドラーなので何もしない
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_level1_handles_simple_request() {
        // レベル1が簡単なリクエストを処理
        let level1 = Level1Support::new();
        let level2 = Level2Support::new();

        let mut chain = level1;
        chain.set_next(Box::new(level2));
        // level1で処理完了するため、managerは不要

        let result = chain.handle(Request::new("パスワードリセット".to_string(), 1));
        assert!(result.contains("レベル1"));
        assert!(result.contains("パスワードリセット"));
    }

    #[test]
    fn test_level2_handles_medium_request() {
        // レベル2が中程度のリクエストを処理
        let mut level1 = Level1Support::new();
        let level2 = Level2Support::new();

        level1.set_next(Box::new(level2));

        let result = level1.handle(Request::new("アカウント復旧".to_string(), 2));
        assert!(result.contains("レベル2"));
        assert!(result.contains("アカウント復旧"));
    }

    #[test]
    fn test_manager_handles_complex_request() {
        // マネージャーが複雑なリクエストを処理
        let mut level1 = Level1Support::new();
        let mut level2 = Level2Support::new();
        let manager = ManagerSupport::new();

        level2.set_next(Box::new(manager));
        level1.set_next(Box::new(level2));

        let result = level1.handle(Request::new("システム障害".to_string(), 3));
        assert!(result.contains("マネージャー"));
        assert!(result.contains("システム障害"));
    }

    #[test]
    fn test_unhandled_request() {
        // 処理されないリクエスト
        let level1 = Level1Support::new();

        let result = level1.handle(Request::new("不明な問題".to_string(), 5));
        assert!(result.contains("処理できません") || result.contains("対応不可"));
    }

    #[test]
    fn test_logger_chain() {
        // ログレベルのチェーン
        let mut info = InfoLogger::new();
        let mut warning = WarningLogger::new();
        let error = ErrorLogger::new();

        warning.set_next(Box::new(error));
        info.set_next(Box::new(warning));

        // INFOレベルのログ
        let result1 = info.log("通常のメッセージ".to_string(), LogLevel::Info);
        assert!(result1.contains("INFO"));

        // WARNINGレベルのログ
        let result2 = info.log("警告メッセージ".to_string(), LogLevel::Warning);
        assert!(result2.contains("WARNING"));

        // ERRORレベルのログ
        let result3 = info.log("エラーメッセージ".to_string(), LogLevel::Error);
        assert!(result3.contains("ERROR"));
    }

    #[test]
    fn test_chain_order_matters() {
        // チェーンの順序が重要
        let mut level1 = Level1Support::new();
        let level2 = Level2Support::new();

        level1.set_next(Box::new(level2));

        // レベル2の問題は、level1を経由してlevel2で処理される
        let result = level1.handle(Request::new("問題".to_string(), 2));
        assert!(result.contains("レベル2"));
    }
}
