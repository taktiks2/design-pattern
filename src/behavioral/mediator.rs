//! Mediatorパターン
//!
//! オブジェクト間の相互作用をカプセル化し、疎結合を促進するパターン
//!
//! ## Mediatorパターンの価値
//!
//! ### 1. オブジェクト間の複雑な依存関係を整理
//! - 多対多の関係を一対多に変換
//! - Mediatorを介してのみ通信
//! - 結合度を下げる
//!
//! ### 2. 相互作用のロジックを一箇所に集約
//! - 通信ロジックがMediatorに集中
//! - 各オブジェクトは自身の責務に専念
//!
//! ### 3. 実世界での具体例
//!
//! #### ケース1: チャットルーム
//! ```
//! 問題: ユーザー間で直接メッセージを送ると、N対Nの複雑な関係に
//!
//! Mediator を使用:
//!   - ChatRoom（Mediator）がメッセージを仲介
//!   - ユーザーはChatRoomにメッセージを送る
//!   - ChatRoomが適切なユーザーに配信
//!
//! → ユーザー同士は互いを知る必要がない
//! ```
//!
//! ## SOLID原則との関係
//! - **単一責任原則 (SRP)**: 通信の責任をMediatorに集約
//! - **依存性逆転原則 (DIP)**: 具象ではなくMediatorインターフェースに依存

use std::cell::RefCell;
use std::rc::Rc;

/// ユーザー（簡略化版）
pub struct User {
    name: String,
}

impl User {
    pub fn new(name: String, _chatroom: Rc<RefCell<ChatRoom>>) -> Rc<RefCell<Self>> {
        Rc::new(RefCell::new(User { name }))
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn send(&self, message: String) {
        println!("{} が送信: {}", self.name, message);
    }

    pub fn receive(&self, sender: &str, message: &str) {
        println!("{} が {} から受信: {}", self.name, sender, message);
    }
}

/// チャットルーム（Mediator）
pub struct ChatRoom {
    name: String,
    users: Vec<String>, // 簡略化のため名前のみ保持
}

impl ChatRoom {
    pub fn new(name: String) -> Self {
        ChatRoom {
            name,
            users: Vec::new(),
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn register_user(&mut self, user: Rc<RefCell<User>>) {
        let name = user.borrow().name().to_string();
        self.users.push(name);
    }

    pub fn user_count(&self) -> usize {
        self.users.len()
    }

    pub fn broadcast(&self, sender: String, message: String) {
        for user_name in &self.users {
            if user_name != &sender {
                println!("{} に配信: {}", user_name, message);
            }
        }
    }
}

/// 飛行機（簡略化版）
pub struct Aircraft {
    flight_number: String,
}

impl Aircraft {
    pub fn new(flight_number: String, _control_tower: Rc<RefCell<ControlTower>>) -> Rc<RefCell<Self>> {
        Rc::new(RefCell::new(Aircraft { flight_number }))
    }

    pub fn flight_number(&self) -> &str {
        &self.flight_number
    }

    pub fn request_landing(&self) {
        println!("{} が着陸許可を要求", self.flight_number);
    }

    pub fn receive_permission(&self) {
        println!("{} が着陸許可を受信", self.flight_number);
    }
}

/// 管制塔（Mediator）
pub struct ControlTower {
    aircraft_list: Vec<String>, // 簡略化のため便名のみ保持
}

impl ControlTower {
    pub fn new() -> Self {
        ControlTower {
            aircraft_list: Vec::new(),
        }
    }

    pub fn register_aircraft(&mut self, aircraft: Rc<RefCell<Aircraft>>) {
        let flight_number = aircraft.borrow().flight_number().to_string();
        self.aircraft_list.push(flight_number);
    }

    pub fn aircraft_count(&self) -> usize {
        self.aircraft_list.len()
    }

    pub fn request_landing(&self, flight_number: String) {
        println!("管制塔: {} の着陸を許可", flight_number);
        
        // 他の飛行機に待機を通知（簡略化）
        for aircraft_flight in &self.aircraft_list {
            if aircraft_flight != &flight_number {
                println!("  → {} に待機を指示", aircraft_flight);
            }
        }
    }
}

impl Default for ControlTower {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_chatroom_send_message() {
        // チャットルームでメッセージ送信
        let chatroom = Rc::new(RefCell::new(ChatRoom::new("技術談話室".to_string())));
        
        let alice = User::new("Alice".to_string(), chatroom.clone());
        let bob = User::new("Bob".to_string(), chatroom.clone());
        
        chatroom.borrow_mut().register_user(alice.clone());
        chatroom.borrow_mut().register_user(bob.clone());
        
        // Aliceがメッセージを送信
        alice.borrow().send("こんにちは！".to_string());
        
        // チャットルームを介してブロードキャスト
        chatroom.borrow().broadcast("Alice".to_string(), "こんにちは！".to_string());
        
        // メッセージ履歴を確認（実装による）
        assert_eq!(chatroom.borrow().user_count(), 2);
    }

    #[test]
    fn test_multiple_users_communication() {
        // 複数ユーザーの通信
        let chatroom = Rc::new(RefCell::new(ChatRoom::new("開発チーム".to_string())));
        
        let alice = User::new("Alice".to_string(), chatroom.clone());
        let bob = User::new("Bob".to_string(), chatroom.clone());
        let charlie = User::new("Charlie".to_string(), chatroom.clone());
        
        chatroom.borrow_mut().register_user(alice.clone());
        chatroom.borrow_mut().register_user(bob.clone());
        chatroom.borrow_mut().register_user(charlie.clone());
        
        assert_eq!(chatroom.borrow().user_count(), 3);
        
        // 各ユーザーがメッセージを送信
        alice.borrow().send("プロジェクト開始".to_string());
        chatroom.borrow().broadcast("Alice".to_string(), "プロジェクト開始".to_string());
        
        bob.borrow().send("了解しました".to_string());
        charlie.borrow().send("準備完了".to_string());
    }

    #[test]
    fn test_air_traffic_control() {
        // 航空管制システム
        let control_tower = Rc::new(RefCell::new(ControlTower::new()));
        
        let flight1 = Aircraft::new("JAL123".to_string(), control_tower.clone());
        let flight2 = Aircraft::new("ANA456".to_string(), control_tower.clone());
        
        control_tower.borrow_mut().register_aircraft(flight1.clone());
        control_tower.borrow_mut().register_aircraft(flight2.clone());
        
        // 飛行機が管制塔に着陸許可を要求
        flight1.borrow().request_landing();
        
        // 管制塔が許可を出す
        control_tower.borrow().request_landing("JAL123".to_string());
        
        assert_eq!(control_tower.borrow().aircraft_count(), 2);
    }

    #[test]
    fn test_chatroom_name() {
        // チャットルームの名前
        let chatroom = Rc::new(RefCell::new(ChatRoom::new("Rust勉強会".to_string())));
        
        assert_eq!(chatroom.borrow().name(), "Rust勉強会");
    }

    #[test]
    fn test_user_interaction_through_mediator() {
        // Mediatorを介したユーザーの相互作用
        let chatroom = Rc::new(RefCell::new(ChatRoom::new("チーム".to_string())));
        
        let alice = User::new("Alice".to_string(), chatroom.clone());
        let bob = User::new("Bob".to_string(), chatroom.clone());
        
        chatroom.borrow_mut().register_user(alice.clone());
        chatroom.borrow_mut().register_user(bob.clone());
        
        // ユーザーは互いを直接知らない（Mediatorを通してのみ通信）
        alice.borrow().send("質問があります".to_string());
        chatroom.borrow().broadcast("Alice".to_string(), "質問があります".to_string());
        
        bob.borrow().send("どうぞ".to_string());
        
        // Mediatorが仲介することで疎結合を実現
    }

    #[test]
    fn test_empty_chatroom() {
        // 空のチャットルーム
        let chatroom = Rc::new(RefCell::new(ChatRoom::new("空室".to_string())));
        
        assert_eq!(chatroom.borrow().user_count(), 0);
    }
}
