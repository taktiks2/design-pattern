//! Compositeパターン
//!
//! オブジェクトをツリー構造で表現し、個別のオブジェクトと複合オブジェクトを
//! 統一的に扱えるようにするパターン
//!
//! ## Compositeパターンの価値
//!
//! ### 1. 単一オブジェクトと複合オブジェクトを統一的に扱える
//! - **問題**: ファイルとディレクトリは異なる型だが、サイズ計算などで同じように扱いたい
//! - **解決**: 共通のトレイト（`FileSystemComponent`）で統一し、再帰的に処理できる
//! - **メリット**: クライアントコードは葉ノード（File）か複合ノード（Directory）かを区別不要
//!
//! ### 2. 階層構造（ツリー構造）を自然に表現できる
//! - ファイルシステム、組織図、GUI部品の階層など、現実世界の階層構造をそのまま表現
//! - ネストの深さに制限がなく、柔軟な構造を作れる
//! - 例: ディレクトリ → サブディレクトリ → ファイル という任意の深さの階層
//!
//! ### 3. 再帰的処理がシンプルに書ける
//! - ディレクトリのサイズ = 配下のすべてのコンポーネントのサイズの合計
//! - この計算が再帰的に機能し、コードが非常にシンプルになる
//! - クライアントは「葉か枝か」を気にせず、同じインターフェースで操作できる
//!
//! ### 4. 実世界での具体例
//!
//! #### ケース1: ファイルシステム
//! ```text
//! - ファイル: サイズを持つ葉ノード
//! - ディレクトリ: 配下のファイル・ディレクトリを持つ複合ノード
//!
//! → 「ディレクトリのサイズを計算する」という操作が、
//!    ファイルでもディレクトリでも統一的に実行できる
//! ```
//!
//! #### ケース2: 組織図
//! ```text
//! - 社員: 給与を持つ葉ノード
//! - 部署: 配下の社員や部署を持つ複合ノード
//!
//! → 「部署全体の給与総額を計算する」という操作が、
//!    個人でも部署でも統一的に実行できる
//! ```
//!
//! #### ケース3: GUIコンポーネント
//! ```text
//! - Button, Label: 単一の UI 部品（葉ノード）
//! - Panel, Window: 複数の UI 部品を含むコンテナ（複合ノード）
//!
//! → draw(), resize() などの操作を、個別部品でもコンテナでも
//!    統一的に呼び出せる（再帰的に描画が実行される）
//! ```
//!
//! #### ケース4: グラフィックス（図形の集合）
//! ```text
//! - Circle, Rectangle: 個別の図形（葉ノード）
//! - Group: 複数の図形をまとめたグループ（複合ノード）
//!
//! → グループ全体を移動・回転・描画する操作が、
//!    個別図形と同じインターフェースで実行できる
//! ```
//!
//! ### まとめ: Compositeパターンがないと困ること
//! - 葉ノードと複合ノードを区別する条件分岐が必要になる
//! - 階層構造の深さに応じてコードが複雑化する
//! - 新しい種類のノードを追加するたびにクライアントコードを修正する必要がある
//! - 再帰的処理を手動で実装する必要がある
//!
//! ### まとめ: Compositeパターンがあると嬉しいこと
//! - 単一オブジェクトと複合オブジェクトを同じように扱える
//! - 階層構造を自然かつ柔軟に表現できる
//! - クライアントコードがシンプルになる（型による分岐が不要）
//! - 再帰的処理が簡潔に書ける
//! - 新しいコンポーネントの追加が容易（開放閉鎖原則）
//!
//! ## SOLID原則との関係
//! - **単一責任原則 (SRP)**: 各コンポーネントは自身の振る舞いのみを担当
//! - **開放閉鎖原則 (OCP)**: 新しい種類のコンポーネントを既存コードを変更せずに追加可能
//! - **リスコフの置換原則 (LSP)**: FileもDirectoryも`FileSystemComponent`として置き換え可能
//! - **インターフェース分離原則 (ISP)**: クライアントは共通インターフェースのみに依存
//! - **依存性逆転原則 (DIP)**: クライアントは具象クラスではなくトレイトに依存

/// ファイルシステムコンポーネントのトレイト
pub trait FileSystemComponent {
    fn get_size(&self) -> usize;
    fn get_name(&self) -> &str;
    fn display(&self, indent: usize) -> String;
}

/// ファイル（葉ノード）
pub struct File {
    name: String,
    size: usize,
}

impl File {
    pub fn new(name: &str, size: usize) -> Self {
        File {
            name: name.to_string(),
            size,
        }
    }
}

impl FileSystemComponent for File {
    fn get_size(&self) -> usize {
        self.size
    }

    fn get_name(&self) -> &str {
        &self.name
    }

    fn display(&self, indent: usize) -> String {
        format!(
            "{}File: {} ({}bytes)",
            "  ".repeat(indent),
            self.name,
            self.size
        )
    }
}

/// ディレクトリ（複合ノード）
pub struct Directory {
    name: String,
    children: Vec<Box<dyn FileSystemComponent>>,
}

impl Directory {
    pub fn new(name: &str) -> Self {
        Directory {
            name: name.to_string(),
            children: Vec::new(),
        }
    }

    pub fn add(&mut self, component: Box<dyn FileSystemComponent>) {
        self.children.push(component);
    }
}

impl FileSystemComponent for Directory {
    fn get_size(&self) -> usize {
        self.children.iter().map(|c| c.get_size()).sum()
    }

    fn get_name(&self) -> &str {
        &self.name
    }

    fn display(&self, indent: usize) -> String {
        let mut result = format!(
            "{}Directory: {} (total: {}bytes)\n",
            "  ".repeat(indent),
            self.name,
            self.get_size()
        );
        for child in &self.children {
            result.push_str(&child.display(indent + 1));
            result.push('\n');
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_file_size() {
        let file = File::new("test.txt", 100);
        assert_eq!(file.get_size(), 100);
        assert_eq!(file.get_name(), "test.txt");
    }

    #[test]
    fn test_empty_directory() {
        let dir = Directory::new("empty");
        assert_eq!(dir.get_size(), 0);
        assert_eq!(dir.get_name(), "empty");
    }

    #[test]
    fn test_directory_with_files() {
        let mut dir = Directory::new("documents");
        dir.add(Box::new(File::new("file1.txt", 100)));
        dir.add(Box::new(File::new("file2.txt", 200)));
        dir.add(Box::new(File::new("file3.txt", 300)));

        assert_eq!(dir.get_size(), 600);
    }

    #[test]
    fn test_nested_directories() {
        let mut root = Directory::new("root");

        let mut dir1 = Directory::new("dir1");
        dir1.add(Box::new(File::new("file1.txt", 100)));
        dir1.add(Box::new(File::new("file2.txt", 200)));

        let mut dir2 = Directory::new("dir2");
        dir2.add(Box::new(File::new("file3.txt", 300)));

        root.add(Box::new(dir1));
        root.add(Box::new(dir2));
        root.add(Box::new(File::new("readme.txt", 50)));

        // Total: 100 + 200 + 300 + 50 = 650
        assert_eq!(root.get_size(), 650);
    }

    #[test]
    fn test_deeply_nested_structure() {
        let mut root = Directory::new("root");
        let mut level1 = Directory::new("level1");
        let mut level2 = Directory::new("level2");
        let mut level3 = Directory::new("level3");

        level3.add(Box::new(File::new("deep_file.txt", 1000)));
        level2.add(Box::new(level3));
        level1.add(Box::new(level2));
        root.add(Box::new(level1));

        assert_eq!(root.get_size(), 1000);
    }

    #[test]
    fn test_display_hierarchy() {
        let mut root = Directory::new("project");
        root.add(Box::new(File::new("README.md", 50)));

        let mut src = Directory::new("src");
        src.add(Box::new(File::new("main.rs", 200)));
        src.add(Box::new(File::new("lib.rs", 150)));

        root.add(Box::new(src));

        let display = root.display(0);
        assert!(display.contains("project"));
        assert!(display.contains("README.md"));
        assert!(display.contains("src"));
        assert!(display.contains("main.rs"));
        assert!(display.contains("lib.rs"));
    }
}
