//! Template Methodパターン
//!
//! アルゴリズムの骨組みを定義し、一部のステップをサブクラスに委譲するパターン
//!
//! ## Template Methodパターンの価値
//!
//! ### 1. アルゴリズムの骨組みを共通化
//! - 共通の処理フローを親で定義
//! - 可変部分のみをサブクラスで実装
//! - コードの重複を削減
//!
//! ### 2. Hollywood原則を実現
//! - "Don't call us, we'll call you"
//! - 親クラスが子クラスのメソッドを呼び出す
//! - 制御の反転（IoC）
//!
//! ### 3. 実世界での具体例
//!
//! #### ケース1: データ処理パイプライン
//! ```
//! 問題: CSV、JSON、XMLなど、データ形式は違うが処理フローは同じ
//!
//! Template Method を使用:
//!   - DataProcessor（テンプレート）
//!     1. データ読み込み（抽象）
//!     2. データ検証（共通）
//!     3. データ変換（抽象）
//!     4. データ保存（共通）
//!
//! → 各フォーマットは読み込みと変換のみ実装すればよい
//! ```
//!
//! ## SOLID原則との関係
//! - **開放閉鎖原則 (OCP)**: 新しい実装を追加してもテンプレートは変更不要
//! - **依存性逆転原則 (DIP)**: 具象ではなく抽象メソッドに依存

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tea_preparation() {
        // お茶の準備プロセス
        let tea = Tea;
        let result = tea.prepare_beverage();
        
        // お茶特有のステップが含まれる
        assert!(result.contains("ティーバッグ"));
        assert!(result.contains("レモン"));
    }

    #[test]
    fn test_coffee_preparation() {
        // コーヒーの準備プロセス
        let coffee = Coffee;
        let result = coffee.prepare_beverage();
        
        // コーヒー特有のステップが含まれる
        assert!(result.contains("コーヒー豆"));
        assert!(result.contains("砂糖とミルク"));
    }

    #[test]
    fn test_beverage_preparation_order() {
        // 準備の順序が正しいことを確認
        let tea = Tea;
        let result = tea.prepare_beverage();
        
        // 水を沸騰 → ティーバッグ → カップに注ぐ → レモンの順
        let boil_pos = result.find("水を沸騰").unwrap();
        let brew_pos = result.find("ティーバッグ").unwrap();
        let pour_pos = result.find("カップに注ぐ").unwrap();
        let condiments_pos = result.find("レモン").unwrap();
        
        assert!(boil_pos < brew_pos);
        assert!(brew_pos < pour_pos);
        assert!(pour_pos < condiments_pos);
    }

    #[test]
    fn test_html_document() {
        // HTMLドキュメント生成
        let html = HtmlDocument::new("テストページ".to_string());
        let result = html.generate();
        
        assert!(result.contains("<html>"));
        assert!(result.contains("テストページ"));
        assert!(result.contains("</html>"));
    }

    #[test]
    fn test_markdown_document() {
        // Markdownドキュメント生成
        let markdown = MarkdownDocument::new("テストページ".to_string());
        let result = markdown.generate();
        
        assert!(result.contains("# テストページ"));
        assert!(result.contains("Markdown"));
    }

    #[test]
    fn test_document_generation_structure() {
        // ドキュメント生成の構造が正しい
        let html = HtmlDocument::new("タイトル".to_string());
        let result = html.generate();
        
        // ヘッダー → ボディ → フッターの順
        let header_pos = result.find("<html>").unwrap();
        let body_pos = result.find("<body>").unwrap();
        let footer_pos = result.find("</html>").unwrap();
        
        assert!(header_pos < body_pos);
        assert!(body_pos < footer_pos);
    }
}
