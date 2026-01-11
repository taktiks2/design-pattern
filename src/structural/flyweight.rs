//! Flyweightパターン
//!
//! 多数の細かいオブジェクトを効率的に共有するパターン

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
