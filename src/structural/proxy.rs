//! Proxyパターン
//!
//! 別のオブジェクトへのアクセスを制御するための代理オブジェクトを提供するパターン

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_real_image_loads_and_displays() {
        let image = RealImage::new("photo.jpg");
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
