use std::sync::OnceLock;

/// シングルトンパターンの例: カード管理システム
///
/// GoFのシングルトンパターンでは、クラスのインスタンスが
/// プログラム全体で唯一であることを保証します。
struct Card {
    number: i32,
    name: String,
}

impl Card {
    fn new(number: i32, name: String) -> Self {
        Self { number, name }
    }
}

/// シングルトンパターンを実装したCardManager
///
/// このクラスはアプリケーション全体で1つのインスタンスのみを持ちます。
///
/// # 不変シングルトンのベストプラクティス
///
/// シングルトンパターンでは、インスタンスを**不変**にすることが推奨されます。
/// 理由は以下の通りです：
///
/// - **予測可能性**: プログラムのどこからでも状態を変更できると、副作用が予測困難
/// - **デバッグ容易性**: 「誰が、いつ、状態を変えたのか」の追跡が困難
/// - **テスト容易性**: 各テストが同じシングルトンを共有すると、テスト間で影響が出る
/// - **並行処理の複雑性**: 可変にするとMutexなどのロック機構が必要になる
///
/// 可変な状態が必要な場合は、シングルトンではなく以下のパターンを検討すべきです：
/// - ファクトリーパターン: インスタンスを生成して返す
/// - 依存性注入（DI）: 必要な場所に明示的にインスタンスを渡す
pub struct CardManager {
    cards: Vec<Card>,
}

impl CardManager {
    /// プライベートコンストラクタ
    /// 外部から直接インスタンス化できないようにする
    fn new() -> Self {
        println!("CardManagerのインスタンスを生成しました");
        Self {
            cards: vec![
                Card::new(1, "ハートのエース".to_string()),
                Card::new(2, "スペードのキング".to_string()),
                Card::new(3, "ダイヤのクイーン".to_string()),
            ],
        }
    }

    /// シングルトンインスタンスへのアクセスメソッド
    ///
    /// # Examples
    ///
    /// ```
    /// use design_patterns::singleton::CardManager;
    ///
    /// let manager = CardManager::instance();
    /// manager.show_cards();
    /// ```
    pub fn instance() -> &'static CardManager {
        // staticとconstの違い:
        // - const: コンパイル時にインライン展開され、使用箇所ごとにコピーが埋め込まれる
        // - static: プログラムのメモリ上に固定のアドレスを持ち、プログラム全体で1つの実体のみ
        //
        // シングルトンパターンでは「プログラム全体で1つのインスタンスを共有する」必要があるため、
        // constではなくstaticを使用する。constだと毎回新しいインスタンスがコピーされてしまう。
        //
        // また、staticは固定のメモリアドレスを持つため、&'static参照を返すことができる。
        static INSTANCE: OnceLock<CardManager> = OnceLock::new();
        INSTANCE.get_or_init(CardManager::new)
    }

    /// カード一覧を表示
    pub fn show_cards(&self) {
        println!("=== カード一覧 ===");
        for card in &self.cards {
            println!("  No.{}: {}", card.number, card.name);
        }
    }

    /// カードの枚数を取得
    pub fn count(&self) -> usize {
        self.cards.len()
    }

    // NOTE: add_cardのような可変メソッドは意図的に実装していません
    //
    // シングルトンパターンでは不変性を保つことがベストプラクティスです。
    // グローバルな可変状態は以下の問題を引き起こします：
    //
    // 1. 予測困難な副作用（どこからでも状態を変更できる）
    // 2. デバッグの困難さ（状態変更の追跡が困難）
    // 3. テストの困難さ（テスト間で状態が共有される）
    // 4. 並行処理の複雑性（Mutexなどのロック機構が必要）
    //
    // 可変な状態が必要な場合は、シングルトンではなく以下のパターンを検討してください：
    // - ファクトリーパターン: `create_manager()`でインスタンスを生成
    // - 依存性注入: 必要な箇所に`CardManager`を明示的に渡す
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_singleton_same_instance() {
        // 同じインスタンスであることを確認
        let manager1 = CardManager::instance();
        let manager2 = CardManager::instance();

        // ポインタアドレスが同じであることを確認
        assert_eq!(
            manager1 as *const CardManager, manager2 as *const CardManager,
            "両方のインスタンスは同じオブジェクトを指すべき"
        );
    }

    #[test]
    fn test_initial_cards() {
        let manager = CardManager::instance();
        assert_eq!(manager.count(), 3, "初期状態では3枚のカードがあるべき");
    }

    #[test]
    fn test_show_cards() {
        // パニックしないことを確認
        let manager = CardManager::instance();
        manager.show_cards();
    }
}
