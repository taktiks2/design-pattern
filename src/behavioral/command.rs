//! Commandパターン
//!
//! リクエストをオブジェクトとしてカプセル化し、操作の取り消し・やり直しを可能にするパターン
//!
//! ## Commandパターンの価値
//!
//! ### 1. 操作の履歴管理とUndoが可能
//! - コマンドをオブジェクトとして保存することで、実行履歴を管理
//! - Undo/Redoの実装が容易
//!
//! ### 2. リクエストの送信者と受信者を分離
//! - コマンドを発行する側は、実際の処理の詳細を知る必要がない
//! - 処理のキューイングや遅延実行が可能
//!
//! ### 3. 実世界での具体例
//!
//! #### ケース1: テキストエディタのUndoシステム
//! ```
//! 問題: 文字の挿入、削除、コピーなどの操作を取り消したい
//!
//! Command を使用:
//!   - InsertCommand, DeleteCommand, CopyCommand
//!   - 各コマンドはundo()メソッドを実装
//!
//! → コマンド履歴をスタックで管理し、Ctrl+Zで取り消し
//! ```
//!
//! ## SOLID原則との関係
//! - **単一責任原則 (SRP)**: 各コマンドは1つの操作のみを担当
//! - **開放閉鎖原則 (OCP)**: 新しいコマンドを追加しても既存コードは変更不要

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_turn_on_command() {
        // ライトをオンにするコマンド
        let light = Light::new();
        let command = TurnOnCommand::new(light);
        
        command.execute();
        // 実行後、ライトがオンになっている
    }

    #[test]
    fn test_turn_off_command() {
        // ライトをオフにするコマンド
        let light = Light::new();
        let command = TurnOffCommand::new(light);
        
        command.execute();
        // 実行後、ライトがオフになっている
    }

    #[test]
    fn test_remote_control_execute() {
        // リモコンでコマンドを実行
        let mut remote = RemoteControl::new();
        let light = Light::new();
        
        let on_command = Box::new(TurnOnCommand::new(light.clone()));
        remote.set_command(on_command);
        remote.press_button();
    }

    #[test]
    fn test_command_undo() {
        // コマンドの取り消し
        let mut remote = RemoteControl::new();
        let light = Light::new();
        
        let on_command = Box::new(TurnOnCommand::new(light.clone()));
        remote.set_command(on_command);
        
        remote.press_button(); // オンにする
        remote.press_undo();   // 取り消してオフにする
    }

    #[test]
    fn test_multiple_commands() {
        // 複数のコマンドを順次実行
        let mut remote = RemoteControl::new();
        let light = Light::new();
        
        // オン → オフ → オン
        remote.set_command(Box::new(TurnOnCommand::new(light.clone())));
        remote.press_button();
        
        remote.set_command(Box::new(TurnOffCommand::new(light.clone())));
        remote.press_button();
        
        remote.set_command(Box::new(TurnOnCommand::new(light.clone())));
        remote.press_button();
    }

    #[test]
    fn test_command_history() {
        // コマンド履歴の管理
        let mut remote = RemoteControl::new();
        let light = Light::new();
        
        remote.set_command(Box::new(TurnOnCommand::new(light.clone())));
        remote.press_button();
        
        remote.set_command(Box::new(TurnOffCommand::new(light.clone())));
        remote.press_button();
        
        // 2つのコマンドが実行された
        remote.press_undo(); // 最後のコマンドを取り消し
        remote.press_undo(); // さらに1つ前のコマンドを取り消し
    }

    #[test]
    fn test_fan_commands() {
        // 扇風機のコマンド
        let fan = Fan::new();
        let high_command = FanHighCommand::new(fan.clone());
        let off_command = FanOffCommand::new(fan.clone());
        
        high_command.execute(); // 扇風機を強風に
        off_command.execute();  // 扇風機をオフに
    }

    #[test]
    fn test_different_receivers() {
        // 異なる受信者（Light, Fan）に対するコマンド
        let light = Light::new();
        let fan = Fan::new();
        
        let commands: Vec<Box<dyn Command>> = vec![
            Box::new(TurnOnCommand::new(light)),
            Box::new(FanHighCommand::new(fan)),
        ];
        
        for command in commands {
            command.execute();
        }
    }
}
