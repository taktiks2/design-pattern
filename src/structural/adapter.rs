//! Adapterパターン
//!
//! 既存のインターフェースを別のインターフェースに変換するパターン
//!
//! ## Adapterパターンの価値
//!
//! ### 1. 既存コードを変更せずに新しいインターフェースに適応できる
//! - `VlcPlayer` と `Mp4Player` は既存のライブラリやコード（`AdvancedMediaPlayer`）として存在
//! - これらの既存コードを**一切変更せず**に、新しい `MediaPlayer` インターフェースから使えるようになる
//! - 例: `VlcPlayer::play_vlc()` → `MediaPlayer::play("vlc", file)` として統一インターフェースで利用可能
//!
//! ### 2. 互換性のない2つの世界を橋渡しできる
//! - **新システム**: `MediaPlayer` インターフェースで統一したい
//! - **既存システム**: `AdvancedMediaPlayer` の専用メソッドしかない
//! - **問題**: インターフェースが互換性がない
//! - **解決**: Adapterが橋渡し役となり、既存システムを壊さず新システムに統合できる
//!
//! ### 3. クライアントコードがシンプルになる
//! - Adapterなしの場合: クライアントが各形式ごとに個別処理を記述する必要がある
//! - Adapterありの場合: `player.play(audio_type, file)` のように統一インターフェースで処理できる
//!
//! ### 4. 実世界での具体例
//!
//! #### ケース1: サードパーティライブラリの統合
//! ```text
//! あなたのアプリ: 支払いインターフェース pay(amount)
//! 外部決済API: Stripe, PayPal, 楽天ペイ（それぞれ異なるメソッド）
//!
//! → StripeAdapter, PayPalAdapter, RakutenPayAdapter を作成
//! → アプリからは統一インターフェースで全て利用可能
//! ```
//!
//! #### ケース2: レガシーシステムの移行
//! ```text
//! 新システム: JSON API を想定
//! 旧システム: XML しか返せない
//!
//! → XmlToJsonAdapter を作成
//! → 旧システムを段階的に移行しながら、新システムは一貫性を保てる
//! ```
//!
//! ### まとめ: Adapterパターンがないと困ること
//! - 既存コードを書き換える必要がある（リスク大）
//! - クライアントコードが複雑になる
//! - 統一性のないインターフェースを扱う必要がある
//! - サードパーティライブラリごとに個別対応が必要
//!
//! ### まとめ: Adapterパターンがあると嬉しいこと
//! - 既存コードをそのまま再利用できる
//! - 新旧システムの共存が可能
//! - インターフェースの統一により保守性が向上
//! - サードパーティライブラリの差異を吸収できる
//!
//! ## SOLID原則との関係
//! - **単一責任原則 (SRP)**: アダプターはインターフェース変換という単一の責任のみを持つ
//! - **開放閉鎖原則 (OCP)**: 既存のクラスを変更せず、新しいインターフェースに適応できる
//! - **リスコフの置換原則 (LSP)**: アダプターは期待されるインターフェースを正しく実装
//! - **インターフェース分離原則 (ISP)**: クライアントは必要なインターフェースのみに依存
//! - **依存性逆転原則 (DIP)**: 具象クラスではなくインターフェースに依存

/// 新しいメディアプレーヤーのインターフェース（Target）
pub trait MediaPlayer {
    fn play(&self, audio_type: &str, file_name: &str) -> Result<(), String>;
}

/// 既存の高度なメディアプレーヤーのインターフェース（Adaptee）
pub trait AdvancedMediaPlayer {
    fn play_vlc(&self, file_name: &str);
    fn play_mp4(&self, file_name: &str);
}

/// VLC形式を再生する既存のプレーヤー
pub struct VlcPlayer;

impl AdvancedMediaPlayer for VlcPlayer {
    fn play_vlc(&self, file_name: &str) {
        println!("Playing vlc file: {}", file_name);
    }

    fn play_mp4(&self, _file_name: &str) {
        // VlcPlayerはMP4をサポートしない
    }
}

/// MP4形式を再生する既存のプレーヤー
pub struct Mp4Player;

impl AdvancedMediaPlayer for Mp4Player {
    fn play_vlc(&self, _file_name: &str) {
        // Mp4PlayerはVLCをサポートしない
    }

    fn play_mp4(&self, file_name: &str) {
        println!("Playing mp4 file: {}", file_name);
    }
}

/// メディアアダプター（Adapter）
/// AdvancedMediaPlayerをMediaPlayerインターフェースに適応させる
///
/// ## 実装方式: オブジェクトアダプター（委譲）
/// このアダプターは、内部にAdvancedMediaPlayerのインスタンスを保持し、
/// メソッド呼び出しを委譲することでインターフェース変換を実現します。
///
/// ### Adapterパターンの2つの実装方法
/// 1. **オブジェクトアダプター（委譲）** ← この実装
///    - 柔軟性が高い
///    - 実行時に適応対象を変更可能
///    - Rustでは一般的なアプローチ
/// 2. **クラスアダプター（継承）**
///    - 多重継承が必要
///    - Rustでは多重継承がないため実装困難
pub struct MediaAdapter {
    advanced_player: Box<dyn AdvancedMediaPlayer>, // 委譲先のオブジェクト
    audio_type: String,
}

impl MediaAdapter {
    pub fn new(audio_type: &str) -> Self {
        let advanced_player: Box<dyn AdvancedMediaPlayer> = match audio_type {
            "vlc" => Box::new(VlcPlayer),
            "mp4" => Box::new(Mp4Player),
            _ => panic!("Unsupported audio type for adapter"),
        };

        MediaAdapter {
            advanced_player,
            audio_type: audio_type.to_string(),
        }
    }
}

impl MediaPlayer for MediaAdapter {
    fn play(&self, audio_type: &str, file_name: &str) -> Result<(), String> {
        if audio_type != self.audio_type {
            return Err(format!(
                "Adapter configured for {}, cannot play {}",
                self.audio_type, audio_type
            ));
        }

        // 委譲: 保持しているAdvancedMediaPlayerのメソッドを呼び出す
        match audio_type {
            "vlc" => {
                self.advanced_player.play_vlc(file_name); // VlcPlayerへ委譲
                Ok(())
            }
            "mp4" => {
                self.advanced_player.play_mp4(file_name); // Mp4Playerへ委譲
                Ok(())
            }
            _ => Err(format!("Unsupported format: {}", audio_type)),
        }
    }
}

/// オーディオプレーヤー（Client）
/// MediaPlayerインターフェースを使用し、必要に応じてアダプターを利用
pub struct AudioPlayer;

impl Default for AudioPlayer {
    fn default() -> Self {
        Self::new()
    }
}

impl AudioPlayer {
    pub fn new() -> Self {
        AudioPlayer
    }
}

impl MediaPlayer for AudioPlayer {
    fn play(&self, audio_type: &str, file_name: &str) -> Result<(), String> {
        match audio_type {
            "mp3" => {
                // MP3は直接再生可能
                println!("Playing mp3 file: {}", file_name);
                Ok(())
            }
            "vlc" | "mp4" => {
                // VLCとMP4はアダプター経由で再生
                let adapter = MediaAdapter::new(audio_type);
                adapter.play(audio_type, file_name)
            }
            _ => Err(format!(
                "Invalid media type: {} format not supported",
                audio_type
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_audio_player_plays_mp3() {
        let player = AudioPlayer::new();

        // MP3ファイルは直接再生できる
        let result = player.play("mp3", "song.mp3");
        assert!(result.is_ok());
    }

    #[test]
    fn test_audio_player_plays_mp4_via_adapter() {
        let player = AudioPlayer::new();

        // MP4ファイルはアダプター経由で再生
        let result = player.play("mp4", "video.mp4");
        assert!(result.is_ok());
    }

    #[test]
    fn test_audio_player_plays_vlc_via_adapter() {
        let player = AudioPlayer::new();

        // VLCファイルはアダプター経由で再生
        let result = player.play("vlc", "movie.vlc");
        assert!(result.is_ok());
    }

    #[test]
    fn test_audio_player_rejects_unsupported_format() {
        let player = AudioPlayer::new();

        // サポートされていないフォーマット
        let result = player.play("avi", "movie.avi");
        assert!(result.is_err());
        assert_eq!(
            result.unwrap_err(),
            "Invalid media type: avi format not supported"
        );
    }

    #[test]
    fn test_vlc_player_plays_vlc() {
        let player = VlcPlayer;
        player.play_vlc("movie.vlc");
        // エラーが出なければOK
    }

    #[test]
    fn test_mp4_player_plays_mp4() {
        let player = Mp4Player;
        player.play_mp4("video.mp4");
        // エラーが出なければOK
    }

    #[test]
    fn test_media_adapter_delegates_to_vlc() {
        let adapter = MediaAdapter::new("vlc");
        let result = adapter.play("vlc", "movie.vlc");
        assert!(result.is_ok());
    }

    #[test]
    fn test_media_adapter_delegates_to_mp4() {
        let adapter = MediaAdapter::new("mp4");
        let result = adapter.play("mp4", "video.mp4");
        assert!(result.is_ok());
    }

    #[test]
    fn test_media_adapter_rejects_wrong_format() {
        let adapter = MediaAdapter::new("vlc");
        let result = adapter.play("mp4", "video.mp4");
        assert!(result.is_err());
    }
}
