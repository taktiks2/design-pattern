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
    demo_chain_of_responsibility();
    demo_command();
    demo_interpreter();
    demo_iterator();
    demo_mediator();
    demo_memento();
    demo_observer();
    demo_state();
    demo_strategy();
    demo_template_method();
    demo_visitor();
}

/// Chain of Responsibilityパターンのデモ
pub fn demo_chain_of_responsibility() {
    println!("=== Chain of Responsibilityパターンのデモ ===\n");
    // TODO: 実装予定
    println!("（未実装）\n");
}

/// Commandパターンのデモ
pub fn demo_command() {
    println!("=== Commandパターンのデモ ===\n");
    // TODO: 実装予定
    println!("（未実装）\n");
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
    println!("=== Observerパターンのデモ ===\n");
    // TODO: 実装予定
    println!("（未実装）\n");
}

/// Stateパターンのデモ
pub fn demo_state() {
    println!("=== Stateパターンのデモ ===\n");
    // TODO: 実装予定
    println!("（未実装）\n");
}

/// Strategyパターンのデモ
pub fn demo_strategy() {
    println!("=== Strategyパターンのデモ ===\n");
    // TODO: 実装予定
    println!("（未実装）\n");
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
