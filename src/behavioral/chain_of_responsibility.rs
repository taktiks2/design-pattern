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
//! ```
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_level1_handles_simple_request() {
        // レベル1が簡単なリクエストを処理
        let level1 = Level1Support::new();
        let level2 = Level2Support::new();
        let manager = ManagerSupport::new();
        
        let mut chain = level1;
        chain.set_next(Box::new(level2));
        // managerは使用しない（level1で処理完了）
        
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
