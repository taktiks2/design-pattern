//! Observerパターン
//!
//! オブジェクトの状態変化を他のオブジェクトに自動通知するパターン
//!
//! ## Observerパターンの価値
//!
//! ### 1. オブジェクト間の疎結合を実現
//! - 通知する側（Subject）は、通知される側（Observer）の具体的な実装を知る必要がない
//! - Observerの追加・削除が容易
//!
//! ### 2. 一対多の依存関係を管理
//! - 1つのSubjectの変更が、複数のObserverに自動的に伝播
//! - イベント駆動アーキテクチャの基盤
//!
//! ### 3. 実世界での具体例
//!
//! #### ケース1: ニュース配信システム
//! ```
//! 問題: ニュースが更新されたら、購読者全員に通知したい
//!
//! Observer を使用:
//!   - NewsAgency（Subject）が記事を公開
//!   - EmailSubscriber, SmsSubscriber, AppSubscriber（Observer）が通知を受信
//!
//! → 新しい購読方法を追加しても、NewsAgencyは変更不要
//! ```
//!
//! ## SOLID原則との関係
//! - **開放閉鎖原則 (OCP)**: 新しいObserverを追加してもSubjectは変更不要
//! - **依存性逆転原則 (DIP)**: 具象ではなくObserverトレイトに依存

/// オブザーバーのトレイト
pub trait Observer {
    fn update(&self, message: &str);
}

/// メール購読者
pub struct EmailSubscriber {
    email: String,
}

impl EmailSubscriber {
    pub fn new(email: &str) -> Self {
        EmailSubscriber {
            email: email.to_string(),
        }
    }

    pub fn email(&self) -> &str {
        &self.email
    }
}

impl Observer for EmailSubscriber {
    fn update(&self, message: &str) {
        println!("📧 メール送信 [{}]: {}", self.email, message);
    }
}

/// SMS購読者
pub struct SmsSubscriber {
    phone: String,
}

impl SmsSubscriber {
    pub fn new(phone: &str) -> Self {
        SmsSubscriber {
            phone: phone.to_string(),
        }
    }

    pub fn phone(&self) -> &str {
        &self.phone
    }
}

impl Observer for SmsSubscriber {
    fn update(&self, message: &str) {
        println!("📱 SMS送信 [{}]: {}", self.phone, message);
    }
}

/// ニュース配信元（Subject）
pub struct NewsAgency {
    subscribers: Vec<Box<dyn Observer>>,
}

impl NewsAgency {
    pub fn new() -> Self {
        NewsAgency {
            subscribers: Vec::new(),
        }
    }

    pub fn attach(&mut self, observer: Box<dyn Observer>) {
        self.subscribers.push(observer);
    }

    pub fn detach(&mut self, index: usize) {
        if index < self.subscribers.len() {
            self.subscribers.remove(index);
        }
    }

    pub fn notify_all(&self, message: &str) {
        for subscriber in &self.subscribers {
            subscriber.update(message);
        }
    }

    pub fn publish_news(&mut self, news: &str) {
        println!("\n📰 ニュース速報: {}", news);
        self.notify_all(news);
    }

    pub fn subscriber_count(&self) -> usize {
        self.subscribers.len()
    }
}

impl Default for NewsAgency {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_email_subscriber_receives_notification() {
        // メール購読者が通知を受け取る
        let subscriber = EmailSubscriber::new("user@example.com");
        subscriber.update("新しい記事が公開されました");
        
        assert_eq!(subscriber.email(), "user@example.com");
    }

    #[test]
    fn test_sms_subscriber_receives_notification() {
        // SMS購読者が通知を受け取る
        let subscriber = SmsSubscriber::new("090-1234-5678");
        subscriber.update("速報: 重要なニュース");
        
        assert_eq!(subscriber.phone(), "090-1234-5678");
    }

    #[test]
    fn test_news_agency_notifies_all_subscribers() {
        // ニュース配信元が全購読者に通知
        let mut agency = NewsAgency::new();
        
        let email_sub = Box::new(EmailSubscriber::new("user1@example.com"));
        let sms_sub = Box::new(SmsSubscriber::new("090-1111-2222"));
        
        agency.attach(email_sub);
        agency.attach(sms_sub);
        
        // 記事を公開すると全購読者に通知される
        agency.publish_news("Rustの新バージョンがリリース");
        
        assert_eq!(agency.subscriber_count(), 2);
    }

    #[test]
    fn test_detach_subscriber() {
        // 購読者を削除
        let mut agency = NewsAgency::new();
        
        agency.attach(Box::new(EmailSubscriber::new("user@example.com")));
        agency.attach(Box::new(SmsSubscriber::new("090-1234-5678")));
        
        assert_eq!(agency.subscriber_count(), 2);
        
        // 1人削除
        agency.detach(0);
        assert_eq!(agency.subscriber_count(), 1);
    }

    #[test]
    fn test_multiple_notifications() {
        // 複数回の通知
        let mut agency = NewsAgency::new();
        
        agency.attach(Box::new(EmailSubscriber::new("user@example.com")));
        
        // 複数のニュースを配信
        agency.publish_news("ニュース1");
        agency.publish_news("ニュース2");
        agency.publish_news("ニュース3");
        
        // エラーが出なければOK
    }

    #[test]
    fn test_no_subscribers() {
        // 購読者がいない場合でもエラーにならない
        let mut agency = NewsAgency::new();
        
        assert_eq!(agency.subscriber_count(), 0);
        agency.publish_news("誰も読まないニュース");
        // エラーが出なければOK
    }

    #[test]
    fn test_different_observer_types() {
        // 異なるタイプのオブザーバーを混在
        let mut agency = NewsAgency::new();
        
        agency.attach(Box::new(EmailSubscriber::new("alice@example.com")));
        agency.attach(Box::new(SmsSubscriber::new("090-1111-1111")));
        agency.attach(Box::new(EmailSubscriber::new("bob@example.com")));
        
        assert_eq!(agency.subscriber_count(), 3);
        
        agency.publish_news("重要なお知らせ");
    }
}
