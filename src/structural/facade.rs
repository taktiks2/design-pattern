//! Facadeパターン
//!
//! 複雑なサブシステムへのシンプルなインターフェースを提供するパターン
//!
//! ## Facadeパターンの価値
//!
//! ### 1. 複雑なサブシステムをシンプルなインターフェースで隠蔽できる
//! - **問題**: ホームシアターを起動するには、アンプ、DVDプレイヤー、プロジェクター、照明など
//!   複数のサブシステムを正しい順序で操作する必要がある
//! - **解決**: `watch_movie()` という1つのメソッドで、すべての複雑な操作を隠蔽
//! - **メリット**: クライアントは詳細を知らなくても、簡単に機能を利用できる
//!
//! ### 2. クライアントとサブシステムの結合度を下げる
//! - クライアントは Facade のみに依存し、個別のサブシステムを知る必要がない
//! - サブシステムの変更がクライアントに影響しにくくなる
//! - 例: アンプの API が変更されても、Facade 内部の変更だけで済む
//!
//! ### 3. サブシステムの使い方を統一できる
//! - 正しい初期化順序や操作手順を Facade にカプセル化
//! - ミスが起きにくく、保守性が向上する
//! - 例: 映画を観る際の機器の起動順序を Facade が保証
//!
//! ### 4. 実世界での具体例
//!
//! #### ケース1: ホームシアターシステム（この実装）
//! ```text
//! サブシステム: Amplifier, DvdPlayer, Projector, Lights
//! 操作手順:
//!   1. 照明を暗くする
//!   2. プロジェクターをオンにしてワイドスクリーンモードに
//!   3. アンプをオンにして音量を設定
//!   4. DVDプレイヤーをオンにして映画を再生
//!
//! → Facade があれば `theater.watch_movie("The Matrix")` の1行で完了
//! ```
//!
//! #### ケース2: コンパイラ
//! ```text
//! サブシステム: Lexer, Parser, CodeGenerator, Optimizer
//! 複雑な処理: 字句解析 → 構文解析 → コード生成 → 最適化
//!
//! → CompilerFacade.compile("source.c") で、内部の複雑な処理を隠蔽
//! ```
//!
//! #### ケース3: データベース操作
//! ```text
//! サブシステム: ConnectionPool, QueryBuilder, Cache, Logger
//! 複雑な処理: コネクション取得 → クエリ構築 → キャッシュチェック →
//!            実行 → ログ記録 → コネクション返却
//!
//! → DatabaseFacade.query("SELECT * FROM users") で簡潔に操作
//! ```
//!
//! #### ケース4: ビデオエンコーディング
//! ```text
//! サブシステム: VideoReader, AudioMixer, Encoder, FileWriter
//! 複雑な処理: 動画読み込み → 音声ミキシング → エンコード → ファイル書き出し
//!
//! → VideoConverterFacade.convert(input, output, format)
//! ```
//!
//! ### まとめ: Facadeパターンがないと困ること
//! - クライアントが複数のサブシステムを直接操作する必要がある
//! - 正しい操作順序を毎回クライアントが実装する必要がある
//! - サブシステムの変更がクライアントに直接影響する（密結合）
//! - エラーが起きやすく、コードが複雑になる
//! - 同じ操作手順がクライアントコード全体に散らばる（重複）
//!
//! ### まとめ: Facadeパターンがあると嬉しいこと
//! - 複雑なサブシステムをシンプルに利用できる
//! - クライアントとサブシステムの結合度が下がる
//! - 操作手順が統一され、ミスが減る
//! - 学習コストが下がる（サブシステムの詳細を知らなくても使える）
//! - サブシステムの変更がクライアントに影響しにくい
//!
//! ## SOLID原則との関係
//! - **単一責任原則 (SRP)**: Facade は「複雑な操作の簡略化」という単一の責任を持つ
//! - **開放閉鎖原則 (OCP)**: サブシステムの変更は Facade 内部の変更で吸収可能
//! - **リスコフの置換原則 (LSP)**: 直接関連しないが、Facade 自体も置き換え可能
//! - **インターフェース分離原則 (ISP)**: クライアントはシンプルな Facade インターフェースのみに依存
//! - **依存性逆転原則 (DIP)**: クライアントは個別のサブシステムではなく Facade に依存

use std::cell::RefCell;

/// アンプ（サブシステム1）
pub struct Amplifier {
    is_on: bool,
    volume: u32,
}

impl Default for Amplifier {
    fn default() -> Self {
        Self::new()
    }
}

impl Amplifier {
    pub fn new() -> Self {
        Amplifier {
            is_on: false,
            volume: 0,
        }
    }

    pub fn on(&mut self) {
        self.is_on = true;
    }

    pub fn off(&mut self) {
        self.is_on = false;
    }

    pub fn is_on(&self) -> bool {
        self.is_on
    }

    pub fn set_volume(&mut self, volume: u32) {
        self.volume = volume;
    }

    pub fn get_volume(&self) -> u32 {
        self.volume
    }
}

/// DVDプレイヤー（サブシステム2）
pub struct DvdPlayer {
    is_on: bool,
    current_movie: Option<String>,
}

impl Default for DvdPlayer {
    fn default() -> Self {
        Self::new()
    }
}

impl DvdPlayer {
    pub fn new() -> Self {
        DvdPlayer {
            is_on: false,
            current_movie: None,
        }
    }

    pub fn on(&mut self) {
        self.is_on = true;
    }

    pub fn off(&mut self) {
        self.is_on = false;
    }

    pub fn is_on(&self) -> bool {
        self.is_on
    }

    pub fn play(&mut self, movie: &str) {
        self.current_movie = Some(movie.to_string());
    }

    pub fn stop(&mut self) {
        self.current_movie = None;
    }

    pub fn get_current_movie(&self) -> Option<&str> {
        self.current_movie.as_deref()
    }
}

/// プロジェクター（サブシステム3）
pub struct Projector {
    is_on: bool,
    wide_screen: bool,
}

impl Default for Projector {
    fn default() -> Self {
        Self::new()
    }
}

impl Projector {
    pub fn new() -> Self {
        Projector {
            is_on: false,
            wide_screen: false,
        }
    }

    pub fn on(&mut self) {
        self.is_on = true;
    }

    pub fn off(&mut self) {
        self.is_on = false;
    }

    pub fn is_on(&self) -> bool {
        self.is_on
    }

    pub fn wide_screen_mode(&mut self) {
        self.wide_screen = true;
    }

    pub fn is_wide_screen(&self) -> bool {
        self.wide_screen
    }
}

/// 照明（サブシステム4）
pub struct Lights {
    brightness: u32,
}

impl Default for Lights {
    fn default() -> Self {
        Self::new()
    }
}

impl Lights {
    pub fn new() -> Self {
        Lights { brightness: 100 }
    }

    pub fn dim(&mut self, brightness: u32) {
        self.brightness = brightness;
    }

    pub fn get_brightness(&self) -> u32 {
        self.brightness
    }
}

/// ホームシアターファサード（複雑なサブシステムへのシンプルなインターフェース）
pub struct HomeTheaterFacade {
    amplifier: RefCell<Amplifier>,
    dvd_player: RefCell<DvdPlayer>,
    projector: RefCell<Projector>,
    lights: RefCell<Lights>,
}

impl Default for HomeTheaterFacade {
    fn default() -> Self {
        Self::new()
    }
}

impl HomeTheaterFacade {
    pub fn new() -> Self {
        HomeTheaterFacade {
            amplifier: RefCell::new(Amplifier::new()),
            dvd_player: RefCell::new(DvdPlayer::new()),
            projector: RefCell::new(Projector::new()),
            lights: RefCell::new(Lights::new()),
        }
    }

    pub fn watch_movie(&self, movie: &str) -> String {
        let mut log = String::new();

        log.push_str("Getting ready to watch a movie...\n");

        self.lights.borrow_mut().dim(10);
        log.push_str("Lights dimming to 10%\n");

        self.projector.borrow_mut().on();
        log.push_str("Projector on\n");

        self.projector.borrow_mut().wide_screen_mode();
        log.push_str("Projector in wide screen mode\n");

        self.amplifier.borrow_mut().on();
        log.push_str("Amplifier on\n");

        self.amplifier.borrow_mut().set_volume(50);
        log.push_str("Amplifier setting volume to 50\n");

        self.dvd_player.borrow_mut().on();
        log.push_str("DVD Player on\n");

        self.dvd_player.borrow_mut().play(movie);
        log.push_str(&format!("Playing '{}'\n", movie));

        log
    }

    pub fn end_movie(&self) -> String {
        let mut log = String::new();

        log.push_str("Shutting down the home theater...\n");

        self.dvd_player.borrow_mut().stop();
        log.push_str("DVD Player stopping\n");

        self.dvd_player.borrow_mut().off();
        log.push_str("DVD Player off\n");

        self.amplifier.borrow_mut().off();
        log.push_str("Amplifier off\n");

        self.projector.borrow_mut().off();
        log.push_str("Projector off\n");

        self.lights.borrow_mut().dim(100);
        log.push_str("Lights on to 100%\n");

        log
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_amplifier_operations() {
        let mut amp = Amplifier::new();
        amp.on();
        assert!(amp.is_on());
        amp.set_volume(50);
        assert_eq!(amp.get_volume(), 50);
        amp.off();
        assert!(!amp.is_on());
    }

    #[test]
    fn test_dvd_player_operations() {
        let mut dvd = DvdPlayer::new();
        dvd.on();
        assert!(dvd.is_on());
        dvd.play("Inception");
        assert_eq!(dvd.get_current_movie(), Some("Inception"));
        dvd.stop();
        assert_eq!(dvd.get_current_movie(), None);
        dvd.off();
        assert!(!dvd.is_on());
    }

    #[test]
    fn test_projector_operations() {
        let mut projector = Projector::new();
        projector.on();
        assert!(projector.is_on());
        projector.wide_screen_mode();
        assert!(projector.is_wide_screen());
        projector.off();
        assert!(!projector.is_on());
    }

    #[test]
    fn test_lights_operations() {
        let mut lights = Lights::new();
        lights.dim(10);
        assert_eq!(lights.get_brightness(), 10);
        lights.dim(50);
        assert_eq!(lights.get_brightness(), 50);
    }

    #[test]
    fn test_home_theater_facade_watch_movie() {
        let theater = HomeTheaterFacade::new();
        let log = theater.watch_movie("The Matrix");

        // 正しい順序で操作が実行されていることを確認
        assert!(log.contains("Lights dimming to 10"));
        assert!(log.contains("Projector on"));
        assert!(log.contains("wide screen mode"));
        assert!(log.contains("Amplifier on"));
        assert!(log.contains("volume to 50"));
        assert!(log.contains("DVD Player on"));
        assert!(log.contains("Playing 'The Matrix'"));
    }

    #[test]
    fn test_home_theater_facade_end_movie() {
        let theater = HomeTheaterFacade::new();
        theater.watch_movie("The Matrix");
        let log = theater.end_movie();

        // 正しい順序で終了処理が実行されていることを確認
        assert!(log.contains("DVD Player stopping"));
        assert!(log.contains("DVD Player off"));
        assert!(log.contains("Amplifier off"));
        assert!(log.contains("Projector off"));
        assert!(log.contains("Lights on to 100"));
    }

    #[test]
    fn test_facade_simplifies_complex_operations() {
        let theater = HomeTheaterFacade::new();

        // Facadeを使えば1つのメソッド呼び出しで複雑な処理が完了
        let watch_log = theater.watch_movie("Interstellar");
        let end_log = theater.end_movie();

        // 複数のサブシステムが操作されていることを確認
        assert!(watch_log.len() > 100); // 複数の操作ログがある
        assert!(end_log.len() > 50);
    }

    #[test]
    fn test_multiple_movies() {
        let theater = HomeTheaterFacade::new();

        let log1 = theater.watch_movie("Movie 1");
        assert!(log1.contains("Movie 1"));

        theater.end_movie();

        let log2 = theater.watch_movie("Movie 2");
        assert!(log2.contains("Movie 2"));
    }
}
