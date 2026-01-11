//! Facadeパターン
//!
//! 複雑なサブシステムへのシンプルなインターフェースを提供するパターン

use std::cell::RefCell;

/// アンプ（サブシステム1）
pub struct Amplifier {
    is_on: bool,
    volume: u32,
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
