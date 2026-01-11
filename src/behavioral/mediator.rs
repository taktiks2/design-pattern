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
        alice.borrow_mut().send("こんにちは！".to_string());
        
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
        alice.borrow_mut().send("プロジェクト開始".to_string());
        bob.borrow_mut().send("了解しました".to_string());
        charlie.borrow_mut().send("準備完了".to_string());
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
        flight1.borrow_mut().request_landing();
        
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
        alice.borrow_mut().send("質問があります".to_string());
        bob.borrow_mut().send("どうぞ".to_string());
        
        // Mediatorが仲介することで疎結合を実現
    }

    #[test]
    fn test_empty_chatroom() {
        // 空のチャットルーム
        let chatroom = Rc::new(RefCell::new(ChatRoom::new("空室".to_string())));
        
        assert_eq!(chatroom.borrow().user_count(), 0);
    }
}
