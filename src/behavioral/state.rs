//! Stateパターン
//!
//! オブジェクトの内部状態に応じて振る舞いを変更するパターン
//!
//! ## Stateパターンの価値
//!
//! ### 1. 状態ごとの振る舞いをカプセル化
//! - 複雑なif/elseやmatchを排除
//! - 各状態の振る舞いを独立したクラスに分離
//!
//! ### 2. 状態遷移を明示的に管理
//! - 状態間の遷移ロジックが明確
//! - 不正な状態遷移を防ぐ
//!
//! ### 3. 実世界での具体例
//!
//! #### ケース1: 自動販売機
//! ```
//! 問題: お金投入前、お金投入後、商品選択後で動作が変わる
//!
//! State を使用:
//!   - NoMoneyState（お金なし）
//!   - HasMoneyState（お金あり）
//!   - SoldState（販売中）
//!
//! → 各状態で可能な操作と次の状態が明確
//! ```
//!
//! ## SOLID原則との関係
//! - **単一責任原則 (SRP)**: 各状態クラスは1つの状態の振る舞いのみを担当
//! - **開放閉鎖原則 (OCP)**: 新しい状態を追加しても既存の状態は変更不要

/// ドキュメントの状態トレイト
pub trait DocumentState {
    fn publish(self: Box<Self>) -> Box<dyn DocumentState>;
    fn moderate(self: Box<Self>) -> Box<dyn DocumentState>;
    fn render(&self) -> String;
    fn name(&self) -> &str;
}

/// 下書き状態
pub struct DraftState;

impl DocumentState for DraftState {
    fn publish(self: Box<Self>) -> Box<dyn DocumentState> {
        println!("⚠️  下書き状態からは直接公開できません");
        self
    }

    fn moderate(self: Box<Self>) -> Box<dyn DocumentState> {
        println!("📝 下書きを審査に提出しました");
        Box::new(ModerationState)
    }

    fn render(&self) -> String {
        "【下書き】編集中のドキュメント".to_string()
    }

    fn name(&self) -> &str {
        "Draft"
    }
}

/// 審査中状態
pub struct ModerationState;

impl DocumentState for ModerationState {
    fn publish(self: Box<Self>) -> Box<dyn DocumentState> {
        println!("✅ 審査が完了し、ドキュメントを公開しました");
        Box::new(PublishedState)
    }

    fn moderate(self: Box<Self>) -> Box<dyn DocumentState> {
        println!("⚠️  既に審査中です");
        self
    }

    fn render(&self) -> String {
        "【審査中】レビュー待ちのドキュメント".to_string()
    }

    fn name(&self) -> &str {
        "Moderation"
    }
}

/// 公開済み状態
pub struct PublishedState;

impl DocumentState for PublishedState {
    fn publish(self: Box<Self>) -> Box<dyn DocumentState> {
        println!("⚠️  既に公開済みです");
        self
    }

    fn moderate(self: Box<Self>) -> Box<dyn DocumentState> {
        println!("⚠️  公開済みドキュメントは審査に戻せません");
        self
    }

    fn render(&self) -> String {
        "【公開済み】一般公開中のドキュメント".to_string()
    }

    fn name(&self) -> &str {
        "Published"
    }
}

/// ドキュメント（コンテキスト）
pub struct Document {
    state: Box<dyn DocumentState>,
}

impl Document {
    pub fn new() -> Self {
        Document {
            state: Box::new(DraftState),
        }
    }

    pub fn publish(&mut self) {
        let state = std::mem::replace(&mut self.state, Box::new(DraftState));
        self.state = state.publish();
    }

    pub fn moderate(&mut self) {
        let state = std::mem::replace(&mut self.state, Box::new(DraftState));
        self.state = state.moderate();
    }

    pub fn render(&self) -> String {
        self.state.render()
    }

    pub fn get_state_name(&self) -> &str {
        self.state.name()
    }
}

impl Default for Document {
    fn default() -> Self {
        Self::new()
    }
}

/// 信号機の状態トレイト
pub trait TrafficLightState {
    fn change(self: Box<Self>) -> Box<dyn TrafficLightState>;
    fn name(&self) -> &str;
}

/// 赤信号
pub struct RedLight;

impl TrafficLightState for RedLight {
    fn change(self: Box<Self>) -> Box<dyn TrafficLightState> {
        println!("🟢 赤 → 青");
        Box::new(GreenLight)
    }

    fn name(&self) -> &str {
        "Red"
    }
}

/// 青信号
pub struct GreenLight;

impl TrafficLightState for GreenLight {
    fn change(self: Box<Self>) -> Box<dyn TrafficLightState> {
        println!("🟡 青 → 黄");
        Box::new(YellowLight)
    }

    fn name(&self) -> &str {
        "Green"
    }
}

/// 黄信号
pub struct YellowLight;

impl TrafficLightState for YellowLight {
    fn change(self: Box<Self>) -> Box<dyn TrafficLightState> {
        println!("🔴 黄 → 赤");
        Box::new(RedLight)
    }

    fn name(&self) -> &str {
        "Yellow"
    }
}

/// 信号機
pub struct TrafficLight {
    state: Box<dyn TrafficLightState>,
}

impl TrafficLight {
    pub fn new() -> Self {
        TrafficLight {
            state: Box::new(RedLight),
        }
    }

    pub fn change(&mut self) {
        let state = std::mem::replace(&mut self.state, Box::new(RedLight));
        self.state = state.change();
    }

    pub fn current_state(&self) -> &str {
        self.state.name()
    }
}

impl Default for TrafficLight {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_document_draft_state() {
        // ドキュメントが下書き状態
        let mut document = Document::new();
        
        assert_eq!(document.get_state_name(), "Draft");
        
        // 下書き状態では公開できない
        document.publish();
        assert_eq!(document.get_state_name(), "Draft");
    }

    #[test]
    fn test_document_moderation_state() {
        // ドキュメントを審査中状態に遷移
        let mut document = Document::new();
        
        document.moderate();
        assert_eq!(document.get_state_name(), "Moderation");
    }

    #[test]
    fn test_document_published_state() {
        // ドキュメントを公開状態に遷移
        let mut document = Document::new();
        
        document.moderate();              // Draft -> Moderation
        document.publish();               // Moderation -> Published
        assert_eq!(document.get_state_name(), "Published");
    }

    #[test]
    fn test_invalid_state_transition() {
        // 不正な状態遷移を防ぐ
        let mut document = Document::new();
        
        // 下書きから直接公開はできない
        document.publish();
        assert_eq!(document.get_state_name(), "Draft"); // まだ下書き
    }

    #[test]
    fn test_state_workflow() {
        // 完全なワークフロー: Draft -> Moderation -> Published
        let mut document = Document::new();
        
        assert_eq!(document.get_state_name(), "Draft");
        
        document.moderate();
        assert_eq!(document.get_state_name(), "Moderation");
        
        document.publish();
        assert_eq!(document.get_state_name(), "Published");
    }

    #[test]
    fn test_published_document_cannot_be_moderated() {
        // 公開済みドキュメントは審査に戻せない
        let mut document = Document::new();
        
        document.moderate();
        document.publish();
        
        // 公開後に審査しようとしても状態は変わらない
        document.moderate();
        assert_eq!(document.get_state_name(), "Published");
    }

    #[test]
    fn test_traffic_light_states() {
        // 信号機の状態遷移
        let mut light = TrafficLight::new();
        
        assert_eq!(light.current_state(), "Red");
        
        light.change();
        assert_eq!(light.current_state(), "Green");
        
        light.change();
        assert_eq!(light.current_state(), "Yellow");
        
        light.change();
        assert_eq!(light.current_state(), "Red");
    }

    #[test]
    fn test_state_behavior_changes() {
        // 状態によって振る舞いが変わることを確認
        let mut document = Document::new();
        
        // 下書き状態での振る舞い
        let draft_behavior = document.render();
        assert!(draft_behavior.contains("下書き") || draft_behavior.contains("Draft"));
        
        // 審査中状態での振る舞い
        document.moderate();
        let moderation_behavior = document.render();
        assert!(moderation_behavior.contains("審査") || moderation_behavior.contains("Moderation"));
        
        // 公開状態での振る舞い
        document.publish();
        let published_behavior = document.render();
        assert!(published_behavior.contains("公開") || published_behavior.contains("Published"));
    }
}
