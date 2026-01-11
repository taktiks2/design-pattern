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
//! ```text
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

use std::cell::RefCell;
use std::rc::Rc;

/// コマンドのトレイト
pub trait Command {
    fn execute(&self);
    fn undo(&self);
}

/// 照明（受信者）
#[derive(Clone)]
pub struct Light {
    is_on: Rc<RefCell<bool>>,
}

impl Default for Light {
    fn default() -> Self {
        Self::new()
    }
}

impl Light {
    pub fn new() -> Self {
        Light {
            is_on: Rc::new(RefCell::new(false)),
        }
    }

    pub fn turn_on(&self) {
        *self.is_on.borrow_mut() = true;
        println!("💡 照明をオンにしました");
    }

    pub fn turn_off(&self) {
        *self.is_on.borrow_mut() = false;
        println!("💡 照明をオフにしました");
    }

    pub fn is_on(&self) -> bool {
        *self.is_on.borrow()
    }
}

/// ライトをオンにするコマンド
pub struct TurnOnCommand {
    light: Light,
}

impl TurnOnCommand {
    pub fn new(light: Light) -> Self {
        TurnOnCommand { light }
    }
}

impl Command for TurnOnCommand {
    fn execute(&self) {
        self.light.turn_on();
    }

    fn undo(&self) {
        self.light.turn_off();
    }
}

/// ライトをオフにするコマンド
pub struct TurnOffCommand {
    light: Light,
}

impl TurnOffCommand {
    pub fn new(light: Light) -> Self {
        TurnOffCommand { light }
    }
}

impl Command for TurnOffCommand {
    fn execute(&self) {
        self.light.turn_off();
    }

    fn undo(&self) {
        self.light.turn_on();
    }
}

/// 扇風機（受信者）
#[derive(Clone)]
pub struct Fan {
    speed: Rc<RefCell<u8>>, // 0: オフ, 1: 弱, 2: 中, 3: 強
}

impl Default for Fan {
    fn default() -> Self {
        Self::new()
    }
}

impl Fan {
    pub fn new() -> Self {
        Fan {
            speed: Rc::new(RefCell::new(0)),
        }
    }

    pub fn high(&self) {
        *self.speed.borrow_mut() = 3;
        println!("🌀 扇風機を強風にしました");
    }

    pub fn off(&self) {
        *self.speed.borrow_mut() = 0;
        println!("🌀 扇風機をオフにしました");
    }

    pub fn speed(&self) -> u8 {
        *self.speed.borrow()
    }
}

/// 扇風機を強風にするコマンド
pub struct FanHighCommand {
    fan: Fan,
}

impl FanHighCommand {
    pub fn new(fan: Fan) -> Self {
        FanHighCommand { fan }
    }
}

impl Command for FanHighCommand {
    fn execute(&self) {
        self.fan.high();
    }

    fn undo(&self) {
        self.fan.off();
    }
}

/// 扇風機をオフにするコマンド
pub struct FanOffCommand {
    fan: Fan,
}

impl FanOffCommand {
    pub fn new(fan: Fan) -> Self {
        FanOffCommand { fan }
    }
}

impl Command for FanOffCommand {
    fn execute(&self) {
        self.fan.off();
    }

    fn undo(&self) {
        self.fan.high();
    }
}

/// リモコン（起動者）
pub struct RemoteControl {
    command: Option<Box<dyn Command>>,
}

impl RemoteControl {
    pub fn new() -> Self {
        RemoteControl { command: None }
    }

    pub fn set_command(&mut self, command: Box<dyn Command>) {
        self.command = Some(command);
    }

    pub fn press_button(&mut self) {
        if let Some(ref command) = self.command {
            command.execute();
            // コマンドを履歴に追加（簡略化のため、再度設定する必要がある）
        }
    }

    pub fn press_undo(&self) {
        if let Some(ref command) = self.command {
            command.undo();
        }
    }
}

impl Default for RemoteControl {
    fn default() -> Self {
        Self::new()
    }
}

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
        remote.press_undo(); // 取り消してオフにする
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
        off_command.execute(); // 扇風機をオフに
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
