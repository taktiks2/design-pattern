//! Flyweightパターン
//!
//! 多数の細かいオブジェクトを効率的に共有するパターン
//!
//! ## Flyweightパターンの価値
//!
//! ### 1. メモリ使用量を大幅に削減できる
//! - **問題**: 1000文字のテキストで、各文字が個別にスタイル情報（フォント、サイズ、色）を持つと
//!   メモリ使用量が膨大になる
//! - **解決**: 同じスタイルのオブジェクトを共有することで、メモリ使用量を削減
//! - **例**: 1000文字あっても、スタイルが3種類なら、スタイルオブジェクトは3個だけ
//!
//! ### 2. 内部状態と外部状態を分離できる
//! - **内部状態（共有可能）**: フォント、サイズ、色 → すべての同じスタイルの文字で共有
//! - **外部状態（共有不可）**: 文字の位置（x, y）、文字自体 → 各文字固有
//! - 内部状態を共有し、外部状態のみを個別に保持することで効率化
//!
//! ### 3. パフォーマンスが向上する
//! - オブジェクトの生成回数が減る（同じスタイルは再利用）
//! - メモリ使用量が減るため、キャッシュヒット率が向上
//! - ガベージコレクションの負荷が軽減される（オブジェクト数が少ない）
//!
//! ### 4. 実世界での具体例
//!
//! #### ケース1: テキストエディタ（この実装）
//! ```
//! 状況: 10万文字のドキュメントがあり、各文字がフォント、サイズ、色を持つ
//!
//! Flyweight なし:
//!   - 各文字が独自のスタイルオブジェクトを持つ
//!   - 10万個のスタイルオブジェクト → 膨大なメモリ使用量
//!
//! Flyweight あり:
//!   - スタイルの種類（例: 10種類）だけスタイルオブジェクトを生成
//!   - 10個のスタイルオブジェクトを10万文字で共有 → メモリ使用量が1/10000に
//! ```
//!
//! #### ケース2: ゲームのパーティクルシステム
//! ```
//! 状況: 10000個の弾丸や火花が画面上に存在する
//!
//! 内部状態（共有）: テクスチャ、色、エフェクト
//! 外部状態（個別）: 位置、速度、角度
//!
//! → テクスチャやエフェクトを共有し、位置情報のみ個別に保持
//! ```
//!
//! #### ケース3: 木の描画（森のシミュレーション）
//! ```
//! 状況: 10万本の木をレンダリングする
//!
//! 内部状態（共有）: 3Dモデル、テクスチャ（木の種類ごとに数種類）
//! 外部状態（個別）: 位置、回転、スケール
//!
//! → 木の種類が10種類なら、3Dモデルは10個だけ、位置情報は10万個
//! ```
//!
//! #### ケース4: 文字列プール（String Interning）
//! ```
//! 状況: プログラム内で同じ文字列リテラルが何度も使用される
//!
//! Flyweight（文字列プール）:
//!   - 同じ文字列リテラルは1つのオブジェクトとして共有
//!   - "hello" が100箇所で使われても、メモリ上は1つだけ
//! ```
//!
//! ### まとめ: Flyweightパターンがないと困ること
//! - 大量の類似オブジェクトでメモリ使用量が爆発する
//! - オブジェクト生成コストが高く、パフォーマンスが低下する
//! - ガベージコレクションの負荷が増大する
//! - メモリ不足でアプリケーションがクラッシュする可能性がある
//!
//! ### まとめ: Flyweightパターンがあると嬉しいこと
//! - メモリ使用量を劇的に削減できる（特に大量のオブジェクトがある場合）
//! - オブジェクト生成回数が減り、パフォーマンスが向上する
//! - システムのスケーラビリティが向上する
//! - ガベージコレクションの負荷が軽減される
//! - 同じデータの一貫性が保証される（共有オブジェクトを変更すると全体に反映）
//!
//! ## 実装のポイント
//! - **ファクトリー**: 共有オブジェクトの管理にファクトリーパターンを使用
//! - **キャッシュ**: `HashMap` で既存のFlyweightオブジェクトをキャッシュ
//! - **参照カウント**: Rust では `Rc` を使って安全に共有
//!
//! ## SOLID原則との関係
//! - **単一責任原則 (SRP)**: Flyweightは内部状態の保持のみを担当、外部状態は別
//! - **開放閉鎖原則 (OCP)**: 新しいスタイルを追加しても既存コードを変更不要
//! - **リスコフの置換原則 (LSP)**: 共有オブジェクトも個別オブジェクトも同じインターフェース
//! - **インターフェース分離原則 (ISP)**: クライアントは必要なインターフェースのみに依存
//! - **依存性逆転原則 (DIP)**: クライアントは具象クラスではなくファクトリーに依存

use std::collections::HashMap;
use std::rc::Rc;

/// 文字スタイル（共有される内部状態）
pub struct CharacterStyle {
    font: String,
    size: u32,
    color: String,
}

impl CharacterStyle {
    pub fn new(font: &str, size: u32, color: &str) -> Self {
        CharacterStyle {
            font: font.to_string(),
            size,
            color: color.to_string(),
        }
    }

    pub fn get_font(&self) -> &str {
        &self.font
    }

    pub fn get_size(&self) -> u32 {
        self.size
    }

    pub fn get_color(&self) -> &str {
        &self.color
    }
}

/// 文字スタイルファクトリー（Flyweightファクトリー）
pub struct CharacterStyleFactory {
    styles: HashMap<String, Rc<CharacterStyle>>,
}

impl CharacterStyleFactory {
    pub fn new() -> Self {
        CharacterStyleFactory {
            styles: HashMap::new(),
        }
    }

    pub fn get_style(&mut self, font: &str, size: u32, color: &str) -> Rc<CharacterStyle> {
        let key = format!("{}:{}:{}", font, size, color);

        if let Some(style) = self.styles.get(&key) {
            Rc::clone(style)
        } else {
            let style = Rc::new(CharacterStyle::new(font, size, color));
            self.styles.insert(key, Rc::clone(&style));
            style
        }
    }

    pub fn get_cache_size(&self) -> usize {
        self.styles.len()
    }
}

/// 文字（外部状態を持つ）
pub struct Character {
    char: char,
    x: i32,
    y: i32,
    style: Rc<CharacterStyle>,
}

impl Character {
    pub fn new(char: char, x: i32, y: i32, style: Rc<CharacterStyle>) -> Self {
        Character { char, x, y, style }
    }

    pub fn get_char(&self) -> char {
        self.char
    }

    pub fn get_x(&self) -> i32 {
        self.x
    }

    pub fn get_y(&self) -> i32 {
        self.y
    }

    pub fn display(&self) -> String {
        format!(
            "Character '{}' at ({}, {}) with font: {}, size: {}, color: {}",
            self.char,
            self.x,
            self.y,
            self.style.get_font(),
            self.style.get_size(),
            self.style.get_color()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::rc::Rc;

    #[test]
    fn test_character_style_creation() {
        let style = CharacterStyle::new("Arial", 12, "black");
        assert_eq!(style.get_font(), "Arial");
        assert_eq!(style.get_size(), 12);
        assert_eq!(style.get_color(), "black");
    }

    #[test]
    fn test_factory_returns_same_style_for_same_parameters() {
        let mut factory = CharacterStyleFactory::new();
        
        let style1 = factory.get_style("Arial", 12, "black");
        let style2 = factory.get_style("Arial", 12, "black");
        
        // 同じスタイルは同じインスタンスを返す（Rcのポインタが同じ）
        assert!(Rc::ptr_eq(&style1, &style2));
    }

    #[test]
    fn test_factory_returns_different_styles_for_different_parameters() {
        let mut factory = CharacterStyleFactory::new();
        
        let style1 = factory.get_style("Arial", 12, "black");
        let style2 = factory.get_style("Arial", 14, "black"); // サイズが違う
        let style3 = factory.get_style("Times", 12, "black"); // フォントが違う
        
        assert!(!Rc::ptr_eq(&style1, &style2));
        assert!(!Rc::ptr_eq(&style1, &style3));
        assert!(!Rc::ptr_eq(&style2, &style3));
    }

    #[test]
    fn test_factory_cache_size() {
        let mut factory = CharacterStyleFactory::new();
        
        // 3つの異なるスタイルを作成
        factory.get_style("Arial", 12, "black");
        factory.get_style("Arial", 14, "black");
        factory.get_style("Times", 12, "red");
        
        // 同じスタイルを再度要求（キャッシュから返される）
        factory.get_style("Arial", 12, "black");
        factory.get_style("Arial", 14, "black");
        
        // キャッシュには3つのスタイルのみ
        assert_eq!(factory.get_cache_size(), 3);
    }

    #[test]
    fn test_character_with_style() {
        let mut factory = CharacterStyleFactory::new();
        let style = factory.get_style("Arial", 12, "black");
        
        let character = Character::new('A', 10, 20, style);
        assert_eq!(character.get_char(), 'A');
        assert_eq!(character.get_x(), 10);
        assert_eq!(character.get_y(), 20);
    }

    #[test]
    fn test_text_rendering_with_shared_styles() {
        let mut factory = CharacterStyleFactory::new();
        
        // "Hello" という文字列を作成（すべて同じスタイル）
        let style = factory.get_style("Arial", 12, "black");
        
        let characters = vec![
            Character::new('H', 0, 0, Rc::clone(&style)),
            Character::new('e', 10, 0, Rc::clone(&style)),
            Character::new('l', 20, 0, Rc::clone(&style)),
            Character::new('l', 30, 0, Rc::clone(&style)),
            Character::new('o', 40, 0, Rc::clone(&style)),
        ];
        
        // 5文字だが、スタイルは1つのみ共有されている
        assert_eq!(factory.get_cache_size(), 1);
        assert_eq!(characters.len(), 5);
    }

    #[test]
    fn test_memory_efficiency_with_many_characters() {
        let mut factory = CharacterStyleFactory::new();
        
        // 1000文字を作成するが、使用するスタイルは3種類のみ
        let style1 = factory.get_style("Arial", 12, "black");
        let style2 = factory.get_style("Times", 14, "red");
        let style3 = factory.get_style("Courier", 10, "blue");
        
        let mut characters = Vec::new();
        for i in 0..1000 {
            let style = match i % 3 {
                0 => Rc::clone(&style1),
                1 => Rc::clone(&style2),
                _ => Rc::clone(&style3),
            };
            characters.push(Character::new('X', i * 10, 0, style));
        }
        
        // 1000文字あるが、スタイルオブジェクトは3つのみ
        assert_eq!(characters.len(), 1000);
        assert_eq!(factory.get_cache_size(), 3);
    }

    #[test]
    fn test_text_display() {
        let mut factory = CharacterStyleFactory::new();
        let style = factory.get_style("Arial", 12, "black");
        
        let char_a = Character::new('A', 0, 0, Rc::clone(&style));
        let display = char_a.display();
        
        assert!(display.contains('A'));
        assert!(display.contains("Arial"));
        assert!(display.contains("12"));
        assert!(display.contains("black"));
        assert!(display.contains("(0, 0)"));
    }
}
