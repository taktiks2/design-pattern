//! Iteratorパターン
//!
//! コレクションの要素に順次アクセスする方法を提供するパターン
//!
//! ## Iteratorパターンの価値
//!
//! ### 1. 内部構造を隠蔽しながら要素にアクセス
//! - クライアントはコレクションの実装詳細を知る必要がない
//! - 配列、リスト、ツリーなど、異なる構造を統一的に扱える
//!
//! ### 2. 複数の走査方法をサポート
//! - 前方向、逆方向、フィルタリング付きなど
//! - コレクション本体を変更せず、イテレータで制御
//!
//! ### 3. Rustの標準機能
//! - Rustでは`Iterator`トレイトが言語の一部
//! - `for`ループ、`map`、`filter`などで利用
//!
//! ## SOLID原則との関係
//! - **単一責任原則 (SRP)**: 走査の責任をイテレータに分離
//! - **インターフェース分離原則 (ISP)**: 必要な走査機能のみを提供

/// 本
#[derive(Clone)]
pub struct Book {
    title: String,
}

impl Book {
    pub fn new(title: String) -> Self {
        Book { title }
    }

    pub fn title(&self) -> &str {
        &self.title
    }
}

/// 本棚
pub struct BookShelf {
    books: Vec<Book>,
}

impl BookShelf {
    pub fn new() -> Self {
        BookShelf { books: Vec::new() }
    }

    pub fn add_book(&mut self, book: Book) {
        self.books.push(book);
    }

    /// イテレータを取得
    pub fn iter(&self) -> BookShelfIterator {
        BookShelfIterator {
            books: &self.books,
            index: 0,
        }
    }
}

impl Default for BookShelf {
    fn default() -> Self {
        Self::new()
    }
}

/// 本棚のイテレータ
pub struct BookShelfIterator<'a> {
    books: &'a Vec<Book>,
    index: usize,
}

impl<'a> Iterator for BookShelfIterator<'a> {
    type Item = &'a Book;

    fn next(&mut self) -> Option<Self::Item> {
        if self.index < self.books.len() {
            let book = &self.books[self.index];
            self.index += 1;
            Some(book)
        } else {
            None
        }
    }
}

/// 曲
#[derive(Clone)]
pub struct Song {
    title: String,
    artist: String,
}

impl Song {
    pub fn new(title: String, artist: String) -> Self {
        Song { title, artist }
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn artist(&self) -> &str {
        &self.artist
    }
}

/// プレイリスト
pub struct Playlist {
    name: String,
    songs: Vec<Song>,
}

impl Playlist {
    pub fn new(name: String) -> Self {
        Playlist {
            name,
            songs: Vec::new(),
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn add_song(&mut self, song: Song) {
        self.songs.push(song);
    }

    /// イテレータを取得
    pub fn iter(&self) -> PlaylistIterator {
        PlaylistIterator {
            songs: &self.songs,
            index: 0,
        }
    }
}

/// プレイリストのイテレータ
pub struct PlaylistIterator<'a> {
    songs: &'a Vec<Song>,
    index: usize,
}

impl<'a> Iterator for PlaylistIterator<'a> {
    type Item = &'a Song;

    fn next(&mut self) -> Option<Self::Item> {
        if self.index < self.songs.len() {
            let song = &self.songs[self.index];
            self.index += 1;
            Some(song)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_book_shelf_iteration() {
        // 本棚の本を順次取得
        let mut shelf = BookShelf::new();
        shelf.add_book(Book::new("Rustプログラミング入門".to_string()));
        shelf.add_book(Book::new("デザインパターン".to_string()));
        shelf.add_book(Book::new("Clean Code".to_string()));
        
        let titles: Vec<String> = shelf.iter()
            .map(|book| book.title().to_string())
            .collect();
        
        assert_eq!(titles.len(), 3);
        assert_eq!(titles[0], "Rustプログラミング入門");
        assert_eq!(titles[1], "デザインパターン");
        assert_eq!(titles[2], "Clean Code");
    }

    #[test]
    fn test_empty_bookshelf() {
        // 空の本棚
        let shelf = BookShelf::new();
        let count = shelf.iter().count();
        
        assert_eq!(count, 0);
    }

    #[test]
    fn test_iterator_with_filter() {
        // フィルタリング付き走査
        let mut shelf = BookShelf::new();
        shelf.add_book(Book::new("Rust入門".to_string()));
        shelf.add_book(Book::new("Java入門".to_string()));
        shelf.add_book(Book::new("Rust実践".to_string()));
        
        let rust_books: Vec<String> = shelf.iter()
            .filter(|book| book.title().contains("Rust"))
            .map(|book| book.title().to_string())
            .collect();
        
        assert_eq!(rust_books.len(), 2);
        assert!(rust_books[0].contains("Rust"));
        assert!(rust_books[1].contains("Rust"));
    }

    #[test]
    fn test_playlist_iteration() {
        // プレイリストの曲を順次取得
        let mut playlist = Playlist::new("お気に入り".to_string());
        playlist.add_song(Song::new("Song A".to_string(), "Artist 1".to_string()));
        playlist.add_song(Song::new("Song B".to_string(), "Artist 2".to_string()));
        playlist.add_song(Song::new("Song C".to_string(), "Artist 3".to_string()));
        
        assert_eq!(playlist.name(), "お気に入り");
        
        let songs: Vec<String> = playlist.iter()
            .map(|song| song.title().to_string())
            .collect();
        
        assert_eq!(songs.len(), 3);
        assert_eq!(songs[0], "Song A");
    }

    #[test]
    fn test_for_loop_iteration() {
        // forループでの走査
        let mut shelf = BookShelf::new();
        shelf.add_book(Book::new("Book 1".to_string()));
        shelf.add_book(Book::new("Book 2".to_string()));
        
        let mut count = 0;
        for _book in shelf.iter() {
            count += 1;
        }
        
        assert_eq!(count, 2);
    }

    #[test]
    fn test_iterator_chaining() {
        // イテレータのチェーン
        let mut shelf = BookShelf::new();
        shelf.add_book(Book::new("A".to_string()));
        shelf.add_book(Book::new("B".to_string()));
        shelf.add_book(Book::new("C".to_string()));
        
        let first_two: Vec<String> = shelf.iter()
            .take(2)
            .map(|book| book.title().to_string())
            .collect();
        
        assert_eq!(first_two.len(), 2);
        assert_eq!(first_two[0], "A");
        assert_eq!(first_two[1], "B");
    }
}
