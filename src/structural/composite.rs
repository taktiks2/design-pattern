//! Compositeパターン
//!
//! オブジェクトをツリー構造で表現し、個別のオブジェクトと複合オブジェクトを
//! 統一的に扱えるようにするパターン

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
