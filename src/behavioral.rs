//! 振る舞いパターン（Behavioral Patterns）
//!
//! このモジュールには、オブジェクト間の責任分担や相互作用に関するデザインパターンが含まれています。
//!
//! ## 含まれるパターン
//!
//! - **Chain of Responsibility**: 複数のオブジェクトに処理のチャンスを与え、チェーンを伝って処理
//! - **Command**: リクエストをオブジェクトとしてカプセル化
//! - **Interpreter**: 言語の文法を定義し、文を解釈
//! - **Iterator**: コレクションの要素に順次アクセス
//! - **Mediator**: オブジェクト間の相互作用をカプセル化
//! - **Memento**: オブジェクトの状態を保存し、後で復元
//! - **Observer**: 状態変化を依存オブジェクトに自動通知
//! - **State**: 内部状態に応じて振る舞いを変更
//! - **Strategy**: アルゴリズムをカプセル化して交換可能にする
//! - **Template Method**: アルゴリズムの骨組みを定義し、一部をサブクラスに委譲
//! - **Visitor**: データ構造と処理を分離

pub mod chain_of_responsibility;
pub mod command;
pub mod interpreter;
pub mod iterator;
pub mod mediator;
pub mod memento;
pub mod observer;
pub mod state;
pub mod strategy;
pub mod template_method;
pub mod visitor;

/// すべての振る舞いパターンのデモを実行
pub fn run_all_demos() {
    demo_strategy();
    demo_observer();
    demo_command();
    demo_state();
    // 以下は未実装
    // demo_chain_of_responsibility();
    // demo_interpreter();
    // demo_iterator();
    // demo_mediator();
    // demo_memento();
    // demo_template_method();
    // demo_visitor();
}

/// Chain of Responsibilityパターンのデモ
pub fn demo_chain_of_responsibility() {
    println!("=== Chain of Responsibilityパターンのデモ ===\n");
    // TODO: 実装予定
    println!("（未実装）\n");
}

/// Commandパターンのデモ
pub fn demo_command() {
    use command::{Fan, FanHighCommand, FanOffCommand, Light, RemoteControl, TurnOffCommand, TurnOnCommand};

    println!("=== Commandパターンのデモ ===\n");

    println!("1. リモコンで照明を操作:");
    let mut remote = RemoteControl::new();
    let light = Light::new();

    println!("  照明をオンにする:");
    remote.set_command(Box::new(TurnOnCommand::new(light.clone())));
    remote.press_button();

    println!("\n  照明をオフにする:");
    remote.set_command(Box::new(TurnOffCommand::new(light.clone())));
    remote.press_button();

    println!("\n  Undoボタンを押す（オフを取り消し）:");
    remote.press_undo();

    println!("\n2. リモコンで扇風機を操作:");
    let fan = Fan::new();

    println!("  扇風機を強風にする:");
    remote.set_command(Box::new(FanHighCommand::new(fan.clone())));
    remote.press_button();

    println!("\n  扇風機をオフにする:");
    remote.set_command(Box::new(FanOffCommand::new(fan.clone())));
    remote.press_button();

    println!("\n✓ Commandパターンにより、操作をオブジェクト化してUndo機能を実現できました");
}

/// Interpreterパターンのデモ
pub fn demo_interpreter() {
    println!("=== Interpreterパターンのデモ ===\n");
    // TODO: 実装予定
    println!("（未実装）\n");
}

/// Iteratorパターンのデモ
pub fn demo_iterator() {
    println!("=== Iteratorパターンのデモ ===\n");
    // TODO: 実装予定
    println!("（未実装）\n");
}

/// Mediatorパターンのデモ
pub fn demo_mediator() {
    println!("=== Mediatorパターンのデモ ===\n");
    // TODO: 実装予定
    println!("（未実装）\n");
}

/// Mementoパターンのデモ
pub fn demo_memento() {
    println!("=== Mementoパターンのデモ ===\n");
    // TODO: 実装予定
    println!("（未実装）\n");
}

/// Observerパターンのデモ
pub fn demo_observer() {
    use observer::{EmailSubscriber, NewsAgency, SmsSubscriber};

    println!("=== Observerパターンのデモ ===\n");

    println!("1. ニュース配信システムの作成:");
    let mut agency = NewsAgency::new();

    println!("  購読者を登録...");
    agency.attach(Box::new(EmailSubscriber::new("alice@example.com")));
    agency.attach(Box::new(EmailSubscriber::new("bob@example.com")));
    agency.attach(Box::new(SmsSubscriber::new("090-1234-5678")));

    println!("  現在の購読者数: {}\n", agency.subscriber_count());

    // ニュースを配信
    println!("2. ニュースを配信:");
    agency.publish_news("Rustの新バージョンがリリースされました！");

    println!("\n3. 別のニュースを配信:");
    agency.publish_news("デザインパターン学習が完了しました");

    println!("\n✓ Observerパターンにより、1つの変更が複数のオブザーバーに自動通知されました");
}

/// Stateパターンのデモ
pub fn demo_state() {
    use state::{Document, TrafficLight};

    println!("=== Stateパターンのデモ ===\n");

    println!("1. ドキュメントのワークフロー:");
    let mut document = Document::new();

    println!("\n  現在の状態: {}", document.get_state_name());
    println!("  {}", document.render());

    println!("\n  審査に提出:");
    document.moderate();
    println!("  現在の状態: {}", document.get_state_name());
    println!("  {}", document.render());

    println!("\n  公開:");
    document.publish();
    println!("  現在の状態: {}", document.get_state_name());
    println!("  {}", document.render());

    println!("\n2. 信号機の状態遷移:");
    let mut light = TrafficLight::new();

    println!("\n  現在: {}", light.current_state());
    
    light.change();
    println!("  次: {}", light.current_state());
    
    light.change();
    println!("  次: {}", light.current_state());
    
    light.change();
    println!("  次: {}", light.current_state());

    println!("\n✓ Stateパターンにより、状態ごとの振る舞いをカプセル化できました");
}

/// Strategyパターンのデモ
pub fn demo_strategy() {
    use strategy::{AggressiveAttack, BalancedAttack, DefensiveAttack, Enemy};

    println!("=== Strategyパターンのデモ ===\n");

    // 異なる戦略を持つ敵を作成
    println!("1. 異なる戦略を持つ敵キャラクターを生成:");
    
    let aggressive_enemy = Enemy::new("オーク", Box::new(AggressiveAttack));
    println!("\n  {}", aggressive_enemy.perform_attack());
    
    let defensive_enemy = Enemy::new("トータス", Box::new(DefensiveAttack));
    println!("  {}", defensive_enemy.perform_attack());
    
    let balanced_enemy = Enemy::new("ナイト", Box::new(BalancedAttack));
    println!("  {}", balanced_enemy.perform_attack());

    // 戦略の動的な切り替え
    println!("\n2. 戦略の動的な切り替え:");
    let mut dragon = Enemy::new("ドラゴン", Box::new(AggressiveAttack));
    println!("\n  最初の戦略:");
    println!("  {}", dragon.perform_attack());
    
    println!("\n  体力が減ったので防御的に変更:");
    dragon.set_strategy(Box::new(DefensiveAttack));
    println!("  {}", dragon.perform_attack());

    println!("\n✓ Strategyパターンにより、実行時にアルゴリズムを切り替えられました");
}

/// Template Methodパターンのデモ
pub fn demo_template_method() {
    println!("=== Template Methodパターンのデモ ===\n");
    // TODO: 実装予定
    println!("（未実装）\n");
}

/// Visitorパターンのデモ
pub fn demo_visitor() {
    println!("=== Visitorパターンのデモ ===\n");
    // TODO: 実装予定
    println!("（未実装）\n");
}
