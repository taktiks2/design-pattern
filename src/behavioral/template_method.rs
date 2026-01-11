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

/// 飲料準備のテンプレート
pub trait Beverage {
    /// テンプレートメソッド: 飲料準備の全体フロー
    fn prepare_beverage(&self) -> String {
        let mut result = String::new();
        
        result.push_str(&self.boil_water());
        result.push_str("\n");
        result.push_str(&self.brew());
        result.push_str("\n");
        result.push_str(&self.pour_in_cup());
        result.push_str("\n");
        result.push_str(&self.add_condiments());
        
        result
    }

    /// 共通ステップ: 水を沸騰させる
    fn boil_water(&self) -> String {
        "水を沸騰させています...".to_string()
    }

    /// 抽象ステップ: 抽出方法（サブクラスで実装）
    fn brew(&self) -> String;

    /// 共通ステップ: カップに注ぐ
    fn pour_in_cup(&self) -> String {
        "カップに注いでいます...".to_string()
    }

    /// 抽象ステップ: 調味料を追加（サブクラスで実装）
    fn add_condiments(&self) -> String;
}

/// お茶
pub struct Tea;

impl Beverage for Tea {
    fn brew(&self) -> String {
        "ティーバッグを浸しています...".to_string()
    }

    fn add_condiments(&self) -> String {
        "レモンを追加しています".to_string()
    }
}

/// コーヒー
pub struct Coffee;

impl Beverage for Coffee {
    fn brew(&self) -> String {
        "コーヒー豆をドリップしています...".to_string()
    }

    fn add_condiments(&self) -> String {
        "砂糖とミルクを追加しています".to_string()
    }
}

/// ドキュメント生成のテンプレート
pub trait Document {
    /// テンプレートメソッド: ドキュメント生成の全体フロー
    fn generate(&self) -> String {
        let mut result = String::new();
        
        result.push_str(&self.create_header());
        result.push_str("\n");
        result.push_str(&self.create_body());
        result.push_str("\n");
        result.push_str(&self.create_footer());
        
        result
    }

    /// 抽象ステップ: ヘッダー作成
    fn create_header(&self) -> String;

    /// 抽象ステップ: ボディ作成
    fn create_body(&self) -> String;

    /// 抽象ステップ: フッター作成
    fn create_footer(&self) -> String;

    /// 共通ステップ: タイトル取得
    fn title(&self) -> &str;
}

/// HTMLドキュメント
pub struct HtmlDocument {
    title: String,
}

impl HtmlDocument {
    pub fn new(title: String) -> Self {
        HtmlDocument { title }
    }
}

impl Document for HtmlDocument {
    fn create_header(&self) -> String {
        format!("<html>\n<head><title>{}</title></head>", self.title)
    }

    fn create_body(&self) -> String {
        format!("<body>\n<h1>{}</h1>\n<p>HTML形式のドキュメント</p>\n</body>", self.title)
    }

    fn create_footer(&self) -> String {
        "</html>".to_string()
    }

    fn title(&self) -> &str {
        &self.title
    }
}

/// Markdownドキュメント
pub struct MarkdownDocument {
    title: String,
}

impl MarkdownDocument {
    pub fn new(title: String) -> Self {
        MarkdownDocument { title }
    }
}

impl Document for MarkdownDocument {
    fn create_header(&self) -> String {
        format!("# {}", self.title)
    }

    fn create_body(&self) -> String {
        "## 本文\n\nMarkdown形式のドキュメント".to_string()
    }

    fn create_footer(&self) -> String {
        "\n---\n生成日: 2024".to_string()
    }

    fn title(&self) -> &str {
        &self.title
    }
}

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
        assert!(result.contains("水を沸騰"));
        assert!(result.contains("ティーバッグ"));
        assert!(result.contains("カップに注"));
        assert!(result.contains("レモン"));
        
        // 順序確認（簡略化）
        let boil_idx = result.find("水を沸騰");
        let brew_idx = result.find("ティーバッグ");
        
        assert!(boil_idx.is_some());
        assert!(brew_idx.is_some());
        assert!(boil_idx.unwrap() < brew_idx.unwrap());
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
