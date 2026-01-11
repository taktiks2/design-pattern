//! Decoratorパターン
//!
//! オブジェクトに動的に新しい機能を追加するパターン
//!
//! ## Decoratorパターンの価値
//!
//! ### 1. 継承せずに機能を動的に追加できる
//! - **問題**: 継承で機能を追加すると、コンパイル時に決定され、後から変更できない
//! - **解決**: デコレーターで機能を「包む」ことで、実行時に動的に機能を追加・変更できる
//! - **例**: シンプルなコーヒーに、ミルク、砂糖、ホイップクリームを自由に組み合わせられる
//!
//! ### 2. 組み合わせの自由度が高い
//! - デコレーターを複数重ねることで、柔軟な機能の組み合わせを実現
//! - 順序を変えることで異なる結果を得られる
//! - 例: ミルク→砂糖 と 砂糖→ミルク で説明文の順序が変わる
//!
//! ### 3. 単一責任原則に従える
//! - 各デコレーターは1つの責任（機能）のみを持つ
//! - ミルクデコレーター: ミルクを追加するだけ
//! - 砂糖デコレーター: 砂糖を追加するだけ
//! - 複雑な組み合わせは、シンプルなデコレーターを重ねることで実現
//!
//! ### 4. クラスの爆発的増加を防ぐ
//! - **継承の場合**: コーヒー、ミルク入りコーヒー、砂糖入りコーヒー、ミルクと砂糖入りコーヒー...
//!   → 組み合わせごとにクラスが必要（2^n 個のクラス）
//! - **デコレーターの場合**: SimpleCoffee + MilkDecorator + SugarDecorator
//!   → n + 1 個のクラスで済む
//!
//! ### 5. 実世界での具体例
//!
//! #### ケース1: ストリーム処理
//! ```text
//! - 基本ストリーム: FileStream
//! - デコレーター: BufferedStream, CompressedStream, EncryptedStream
//!
//! → FileStream を BufferedStream で包み、さらに EncryptedStream で包む
//!    ことで、バッファリング＋暗号化の機能を動的に追加できる
//! ```
//!
//! #### ケース2: UI コンポーネント
//! ```text
//! - 基本コンポーネント: TextView
//! - デコレーター: ScrollDecorator, BorderDecorator, ShadowDecorator
//!
//! → TextView にスクロール、枠線、影を自由に組み合わせて追加できる
//! ```
//!
//! #### ケース3: HTTPリクエスト
//! ```text
//! - 基本リクエスト: HttpRequest
//! - デコレーター: AuthDecorator, LoggingDecorator, RetryDecorator
//!
//! → リクエストに認証、ログ記録、リトライ機能を動的に追加できる
//! ```
//!
//! #### ケース4: テキスト装飾
//! ```text
//! - 基本テキスト: PlainText
//! - デコレーター: BoldDecorator, ItalicDecorator, UnderlineDecorator
//!
//! → テキストを太字、斜体、下線で自由に装飾できる
//! ```
//!
//! ### まとめ: Decoratorパターンがないと困ること
//! - 継承による機能追加は、コンパイル時に固定される（柔軟性がない）
//! - 組み合わせが増えるとクラス数が爆発的に増える
//! - 既存クラスを変更せずに機能を追加できない
//! - 実行時に機能の追加・削除ができない
//!
//! ### まとめ: Decoratorパターンがあると嬉しいこと
//! - 実行時に動的に機能を追加・削除できる
//! - 既存コードを変更せずに新機能を追加できる（開放閉鎖原則）
//! - 機能の組み合わせが柔軟で、クラス数を削減できる
//! - 各デコレーターが単一責任を持ち、理解・テストしやすい
//! - デコレーターの順序を変えることで異なる振る舞いを実現できる
//!
//! ## SOLID原則との関係
//! - **単一責任原則 (SRP)**: 各デコレーターは1つの機能追加のみを担当
//! - **開放閉鎖原則 (OCP)**: 既存のクラスを変更せず、新しいデコレーターで機能拡張可能
//! - **リスコフの置換原則 (LSP)**: デコレーターは元のオブジェクトと同じインターフェースを実装
//! - **インターフェース分離原則 (ISP)**: クライアントは共通の`Coffee`トレイトのみに依存
//! - **依存性逆転原則 (DIP)**: デコレーターは具象クラスではなく`Coffee`トレイトに依存

/// コーヒーのトレイト
pub trait Coffee {
    fn cost(&self) -> u32;
    fn description(&self) -> String;
}

/// シンプルなコーヒー（基本実装）
pub struct SimpleCoffee;

impl Default for SimpleCoffee {
    fn default() -> Self {
        Self::new()
    }
}

impl SimpleCoffee {
    pub fn new() -> Self {
        SimpleCoffee
    }
}

impl Coffee for SimpleCoffee {
    fn cost(&self) -> u32 {
        100
    }

    fn description(&self) -> String {
        "Simple Coffee".to_string()
    }
}

/// ミルクデコレーター
pub struct MilkDecorator {
    coffee: Box<dyn Coffee>,
}

impl MilkDecorator {
    pub fn new(coffee: Box<dyn Coffee>) -> Self {
        MilkDecorator { coffee }
    }
}

impl Coffee for MilkDecorator {
    fn cost(&self) -> u32 {
        self.coffee.cost() + 50
    }

    fn description(&self) -> String {
        format!("{}, Milk", self.coffee.description())
    }
}

/// 砂糖デコレーター
pub struct SugarDecorator {
    coffee: Box<dyn Coffee>,
}

impl SugarDecorator {
    pub fn new(coffee: Box<dyn Coffee>) -> Self {
        SugarDecorator { coffee }
    }
}

impl Coffee for SugarDecorator {
    fn cost(&self) -> u32 {
        self.coffee.cost() + 20
    }

    fn description(&self) -> String {
        format!("{}, Sugar", self.coffee.description())
    }
}

/// ホイップクリームデコレーター
pub struct WhipDecorator {
    coffee: Box<dyn Coffee>,
}

impl WhipDecorator {
    pub fn new(coffee: Box<dyn Coffee>) -> Self {
        WhipDecorator { coffee }
    }
}

impl Coffee for WhipDecorator {
    fn cost(&self) -> u32 {
        self.coffee.cost() + 70
    }

    fn description(&self) -> String {
        format!("{}, Whipped Cream", self.coffee.description())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_coffee() {
        let coffee = SimpleCoffee::new();
        assert_eq!(coffee.cost(), 100);
        assert_eq!(coffee.description(), "Simple Coffee");
    }

    #[test]
    fn test_coffee_with_milk() {
        let coffee = SimpleCoffee::new();
        let coffee_with_milk = MilkDecorator::new(Box::new(coffee));
        assert_eq!(coffee_with_milk.cost(), 150); // 100 + 50
        assert_eq!(coffee_with_milk.description(), "Simple Coffee, Milk");
    }

    #[test]
    fn test_coffee_with_sugar() {
        let coffee = SimpleCoffee::new();
        let coffee_with_sugar = SugarDecorator::new(Box::new(coffee));
        assert_eq!(coffee_with_sugar.cost(), 120); // 100 + 20
        assert_eq!(coffee_with_sugar.description(), "Simple Coffee, Sugar");
    }

    #[test]
    fn test_coffee_with_whip() {
        let coffee = SimpleCoffee::new();
        let coffee_with_whip = WhipDecorator::new(Box::new(coffee));
        assert_eq!(coffee_with_whip.cost(), 170); // 100 + 70
        assert_eq!(
            coffee_with_whip.description(),
            "Simple Coffee, Whipped Cream"
        );
    }

    #[test]
    fn test_coffee_with_multiple_decorators() {
        let coffee = SimpleCoffee::new();
        let coffee = MilkDecorator::new(Box::new(coffee));
        let coffee = SugarDecorator::new(Box::new(coffee));
        assert_eq!(coffee.cost(), 170); // 100 + 50 + 20
        assert_eq!(coffee.description(), "Simple Coffee, Milk, Sugar");
    }

    #[test]
    fn test_coffee_with_all_decorators() {
        let coffee = SimpleCoffee::new();
        let coffee = MilkDecorator::new(Box::new(coffee));
        let coffee = SugarDecorator::new(Box::new(coffee));
        let coffee = WhipDecorator::new(Box::new(coffee));
        assert_eq!(coffee.cost(), 240); // 100 + 50 + 20 + 70
        assert_eq!(
            coffee.description(),
            "Simple Coffee, Milk, Sugar, Whipped Cream"
        );
    }

    #[test]
    fn test_double_milk() {
        let coffee = SimpleCoffee::new();
        let coffee = MilkDecorator::new(Box::new(coffee));
        let coffee = MilkDecorator::new(Box::new(coffee));
        assert_eq!(coffee.cost(), 200); // 100 + 50 + 50
        assert_eq!(coffee.description(), "Simple Coffee, Milk, Milk");
    }

    #[test]
    fn test_decorator_order_matters_for_description() {
        let coffee1 = SimpleCoffee::new();
        let coffee1 = MilkDecorator::new(Box::new(coffee1));
        let coffee1 = SugarDecorator::new(Box::new(coffee1));

        let coffee2 = SimpleCoffee::new();
        let coffee2 = SugarDecorator::new(Box::new(coffee2));
        let coffee2 = MilkDecorator::new(Box::new(coffee2));

        // 価格は同じ
        assert_eq!(coffee1.cost(), coffee2.cost());
        // 説明は順序が反映される
        assert_eq!(coffee1.description(), "Simple Coffee, Milk, Sugar");
        assert_eq!(coffee2.description(), "Simple Coffee, Sugar, Milk");
    }
}
