//! Proxyパターン
//!
//! 別のオブジェクトへのアクセスを制御するための代理オブジェクトを提供するパターン
//!
//! ## Proxyパターンの価値
//!
//! ### 1. オブジェクトへのアクセスを制御できる
//! - **問題**: 実際のオブジェクトに直接アクセスすると、制御や最適化が困難
//! - **解決**: Proxyが中間に入り、アクセスを制御・監視・最適化できる
//! - **例**: 画像の読み込みが重い場合、Proxyで遅延読み込み（Lazy Loading）を実現
//!
//! ### 2. 主なProxyの種類と用途
//!
//! #### 仮想プロキシ（Virtual Proxy）- この実装の `ProxyImage`
//! - **目的**: 重い処理を遅延実行する（Lazy Loading）
//! - **例**: 画像を実際に表示するまで読み込まない
//! - **メリット**: 起動時間の短縮、メモリ使用量の削減
//!
//! #### 保護プロキシ（Protection Proxy）- この実装の `AccessControlProxy`
//! - **目的**: アクセス権限を制御する
//! - **例**: ログイン済みユーザーのみが画像を閲覧できる
//! - **メリット**: セキュリティの向上、権限管理の集中化
//!
//! #### ログプロキシ（Logging Proxy）- この実装の `LoggingProxy`
//! - **目的**: 操作の記録や監視を行う
//! - **例**: 画像が何回表示されたかをログに記録
//! - **メリット**: デバッグの容易化、監査証跡の記録
//!
//! #### リモートプロキシ（Remote Proxy）
//! - **目的**: リモートオブジェクトへのアクセスを隠蔽
//! - **例**: ネットワーク越しのオブジェクトをローカルのように扱う
//! - **メリット**: ネットワーク処理の複雑さを隠蔽
//!
//! #### キャッシングプロキシ（Caching Proxy）
//! - **目的**: 結果をキャッシュして再利用
//! - **例**: APIレスポンスをキャッシュし、同じリクエストは再利用
//! - **メリット**: パフォーマンスの向上、サーバー負荷の軽減
//!
//! ### 3. 実世界での具体例
//!
//! #### ケース1: 画像の遅延読み込み（この実装）
//! ```
//! 問題: ドキュメントに100枚の画像があり、起動時にすべて読み込むと遅い
//!
//! 解決: ProxyImageを使用
//!   - 起動時: Proxyのみ作成（軽量）
//!   - 表示時: 初めて表示するときだけ実際の画像を読み込む
//!   - 2回目以降: 読み込み済みの画像を再利用
//!
//! → 起動が高速化し、必要な画像のみメモリに読み込まれる
//! ```
//!
//! #### ケース2: データベース接続プール
//! ```
//! 問題: データベース接続の作成は重い処理
//!
//! 解決: ConnectionProxyを使用
//!   - 接続プールから既存の接続を再利用
//!   - 使用後は接続を閉じずにプールに返却
//!   - 接続数を制限し、リソースを保護
//! ```
//!
//! #### ケース3: HTTPリクエストのキャッシュ
//! ```
//! 問題: 同じAPIを何度も呼び出すと無駄が多い
//!
//! 解決: CachingProxyを使用
//!   - 同じリクエストは結果をキャッシュ
//!   - キャッシュにあれば、APIを呼ばず即座に返却
//!   - TTL（有効期限）を設定して古いデータを削除
//! ```
//!
//! #### ケース4: アクセス制御
//! ```
//! 問題: 管理者のみが特定の機能にアクセスできるようにしたい
//!
//! 解決: AccessControlProxyを使用
//!   - ユーザーの権限をチェック
//!   - 権限がある場合のみ実際のオブジェクトにアクセス
//!   - 権限がない場合はエラーを返す
//! ```
//!
//! ### 4. AdapterパターンやDecoratorパターンとの違い
//!
//! - **Adapter**: インターフェースを変換する（互換性のない2つを繋ぐ）
//! - **Decorator**: 機能を追加する（元のオブジェクトを拡張）
//! - **Proxy**: アクセスを制御する（元のオブジェクトと同じインターフェース）
//!
//! ### まとめ: Proxyパターンがないと困ること
//! - 重いオブジェクトをすべて起動時に作成する必要がある（メモリ・時間の無駄）
//! - アクセス制御をクライアント側で実装する必要がある（セキュリティリスク）
//! - ログ記録や監視が各所に散らばる（保守性の低下）
//! - キャッシュや最適化を実装するのが困難
//!
//! ### まとめ: Proxyパターンがあると嬉しいこと
//! - 遅延初期化（Lazy Loading）で起動時間とメモリを節約できる
//! - アクセス制御を透過的に実装できる（セキュリティの向上）
//! - ログ記録や監視を一箇所に集約できる（保守性の向上）
//! - キャッシュによるパフォーマンス向上が容易
//! - クライアントコードを変更せずに制御を追加できる
//! - 複数のProxyを重ねることで、複雑な制御も実現可能
//!
//! ## SOLID原則との関係
//! - **単一責任原則 (SRP)**: Proxyは特定の制御（遅延読み込み、アクセス制御など）に専念
//! - **開放閉鎖原則 (OCP)**: 元のクラスを変更せず、Proxyで新しい制御を追加可能
//! - **リスコフの置換原則 (LSP)**: ProxyはRealImageと同じ`Image`トレイトを実装し、置き換え可能
//! - **インターフェース分離原則 (ISP)**: クライアントは`Image`トレイトのみに依存
//! - **依存性逆転原則 (DIP)**: クライアントは具象クラスではなく`Image`トレイトに依存

/// 画像のトレイト
pub trait Image {
    fn display(&mut self) -> String;
}

/// 実際の画像（重い処理を行う）
pub struct RealImage {
    filename: String,
    loaded: bool,
}

impl RealImage {
    pub fn new(filename: &str) -> Self {
        RealImage {
            filename: filename.to_string(),
            loaded: false,
        }
    }

    fn load(&mut self) -> String {
        self.loaded = true;
        format!("Loading image from disk: {}", self.filename)
    }
}

impl Image for RealImage {
    fn display(&mut self) -> String {
        let mut result = String::new();
        if !self.loaded {
            result.push_str(&self.load());
            result.push('\n');
        }
        result.push_str(&format!("Displaying image: {}", self.filename));
        result
    }
}

/// プロキシ画像（遅延読み込みを実装）
pub struct ProxyImage {
    filename: String,
    real_image: Option<RealImage>,
    load_count: usize,
}

impl ProxyImage {
    pub fn new(filename: &str) -> Self {
        ProxyImage {
            filename: filename.to_string(),
            real_image: None,
            load_count: 0,
        }
    }

    pub fn get_load_count(&self) -> usize {
        self.load_count
    }

    pub fn get_filename(&self) -> &str {
        &self.filename
    }
}

impl Image for ProxyImage {
    fn display(&mut self) -> String {
        if self.real_image.is_none() {
            self.real_image = Some(RealImage::new(&self.filename));
            self.load_count += 1;
        }

        self.real_image.as_mut().unwrap().display()
    }
}

/// アクセス制御プロキシ
pub struct AccessControlProxy<T: Image> {
    image: T,
    has_permission: bool,
}

impl<T: Image> AccessControlProxy<T> {
    pub fn new(image: T, has_permission: bool) -> Self {
        AccessControlProxy {
            image,
            has_permission,
        }
    }
}

impl<T: Image> Image for AccessControlProxy<T> {
    fn display(&mut self) -> String {
        if self.has_permission {
            let mut result = String::from("Access granted\n");
            result.push_str(&self.image.display());
            result
        } else {
            String::from("Access denied: You don't have permission to view this image")
        }
    }
}

/// ログ記録プロキシ
pub struct LoggingProxy<T: Image> {
    image: T,
    access_count: usize,
}

impl<T: Image> LoggingProxy<T> {
    pub fn new(image: T) -> Self {
        LoggingProxy {
            image,
            access_count: 0,
        }
    }

    pub fn get_access_count(&self) -> usize {
        self.access_count
    }
}

impl<T: Image> Image for LoggingProxy<T> {
    fn display(&mut self) -> String {
        self.access_count += 1;
        let mut result = String::from("LOG: Before display\n");
        result.push_str(&self.image.display());
        result.push_str("\nLOG: After display");
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_real_image_loads_and_displays() {
        let mut image = RealImage::new("photo.jpg");
        let result = image.display();
        
        assert!(result.contains("Loading"));
        assert!(result.contains("photo.jpg"));
        assert!(result.contains("Displaying"));
    }

    #[test]
    fn test_proxy_lazy_loading() {
        let mut proxy = ProxyImage::new("photo.jpg");
        
        // 初回表示時に読み込みが発生
        let result1 = proxy.display();
        assert!(result1.contains("Loading"));
        assert!(result1.contains("photo.jpg"));
        
        // 2回目以降は読み込まない
        let result2 = proxy.display();
        assert!(!result2.contains("Loading")); // 読み込みメッセージがない
        assert!(result2.contains("Displaying"));
    }

    #[test]
    fn test_proxy_load_count() {
        let mut proxy = ProxyImage::new("photo.jpg");
        
        assert_eq!(proxy.get_load_count(), 0);
        
        proxy.display();
        assert_eq!(proxy.get_load_count(), 1);
        
        proxy.display();
        proxy.display();
        assert_eq!(proxy.get_load_count(), 1); // 1回のみ読み込まれる
    }

    #[test]
    fn test_multiple_proxies() {
        let mut proxy1 = ProxyImage::new("photo1.jpg");
        let mut proxy2 = ProxyImage::new("photo2.jpg");
        
        let result1 = proxy1.display();
        assert!(result1.contains("photo1.jpg"));
        
        let result2 = proxy2.display();
        assert!(result2.contains("photo2.jpg"));
        
        assert_eq!(proxy1.get_load_count(), 1);
        assert_eq!(proxy2.get_load_count(), 1);
    }

    #[test]
    fn test_access_control_proxy_with_permission() {
        let real_image = RealImage::new("secret.jpg");
        let mut proxy = AccessControlProxy::new(real_image, true);
        
        let result = proxy.display();
        assert!(result.contains("Access granted"));
        assert!(result.contains("Displaying"));
    }

    #[test]
    fn test_access_control_proxy_without_permission() {
        let real_image = RealImage::new("secret.jpg");
        let mut proxy = AccessControlProxy::new(real_image, false);
        
        let result = proxy.display();
        assert!(result.contains("Access denied"));
        assert!(!result.contains("Displaying"));
    }

    #[test]
    fn test_logging_proxy() {
        let real_image = RealImage::new("photo.jpg");
        let mut proxy = LoggingProxy::new(real_image);
        
        let result = proxy.display();
        assert!(result.contains("LOG: Before display"));
        assert!(result.contains("Displaying"));
        assert!(result.contains("LOG: After display"));
        
        assert_eq!(proxy.get_access_count(), 1);
        
        proxy.display();
        assert_eq!(proxy.get_access_count(), 2);
    }

    #[test]
    fn test_combined_proxies() {
        // プロキシを重ねることができる（プロキシの連鎖）
        let real_image = RealImage::new("important.jpg");
        let access_proxy = AccessControlProxy::new(real_image, true);
        let mut logging_proxy = LoggingProxy::new(access_proxy);
        
        let result = logging_proxy.display();
        assert!(result.contains("LOG:"));
        assert!(result.contains("Access granted"));
        assert!(result.contains("Displaying"));
    }

    #[test]
    fn test_proxy_file_info() {
        let proxy = ProxyImage::new("photo.jpg");
        assert_eq!(proxy.get_filename(), "photo.jpg");
    }
}
