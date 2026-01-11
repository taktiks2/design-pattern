//! Facadeパターン
//!
//! 複雑なサブシステムへのシンプルなインターフェースを提供するパターン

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
