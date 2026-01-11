// Abstract Factoryパターン（Abstract Factory Pattern）
//
// ## 概要
// Abstract Factoryパターンは、関連するオブジェクトの集合を、
// その具体的なクラスを指定せずに生成するためのインターフェースを提供する
// 生成に関するデザインパターンです。
//
// ## Factory Methodパターンとの関係
//
// Abstract FactoryとFactory Methodは密接に関連していますが、異なる目的を持ちます：
//
// ### Factory Method（本プロジェクトのfactory.rs参照）
// - **1つの製品**を生成する
// - 例：CharacterFactory → Character（戦士、魔法使い、弓使い）
//
// ```rust
// // Factory Methodの例
// pub trait CharacterFactory {
//     fn create_character(&self) -> Box<dyn Character>;  // 1つの製品
// }
//
// let factory = WarriorFactory::new();
// let character = factory.create_character();  // 戦士のみ生成
// ```
//
// ### Abstract Factory（このファイル）
// - **関連する複数の製品**を一貫して生成する
// - 例：CivilizationFactory → Warrior + Building（戦士と建物のセット）
//
// ```rust
// // Abstract Factoryの例
// pub trait CivilizationFactory {
//     fn create_warrior(&self) -> Box<dyn Warrior>;   // 製品1
//     fn create_building(&self) -> Box<dyn Building>; // 製品2
// }
//
// let factory = JapaneseFactory::new();
// let warrior = factory.create_warrior();   // 侍
// let building = factory.create_building(); // 城
// // ↑ 両方とも「日本」という同じファミリーから生成される
// ```
//
// ### 構造的な違いの比較
//
// ```
// Factory Method パターン
// ├─ WarriorFactory → Warrior
// ├─ MageFactory → Mage
// └─ ArcherFactory → Archer
//    (各ファクトリーは1種類のキャラクターのみ生成)
//
// Abstract Factory パターン
// ├─ JapaneseFactory
// │   ├─ create_warrior() → Samurai（侍）
// │   └─ create_building() → JapaneseCastle（城）
// └─ WesternFactory
//     ├─ create_warrior() → Knight（騎士）
//     └─ create_building() → WesternCastle（城塞）
//    (各ファクトリーは複数の関連製品を生成)
// ```
//
// ### 重要な洞察：Abstract Factory = 複数のFactory Methodの集合
//
// Abstract Factoryの各メソッドは、実質的にFactory Methodです：
//
// ```rust
// pub trait CivilizationFactory {
//     fn create_warrior(&self) -> Box<dyn Warrior>;  // ← これはFactory Method
//     fn create_building(&self) -> Box<dyn Building>; // ← これもFactory Method
// }
// ```
//
// つまり、**Abstract Factory = 複数のFactory Methodをまとめたもの**と考えられます。
//
// ### いつどちらを使うか
//
// | 状況 | 使うパターン |
// |------|------------|
// | **単一の製品**を生成したい | Factory Method |
// | **関連する複数の製品**を一貫して生成したい | Abstract Factory |
// | 製品ファミリーの一貫性が重要 | Abstract Factory |
// | シンプルな生成ロジック | Factory Method |
//
// ### 実用例の比較
//
// **Factory Method が適している場合**:
// - ログ出力クラス（FileLogger, ConsoleLogger, DatabaseLogger）
// - データパーサー（JSONParser, XMLParser, YAMLParser）
// - 単一のオブジェクトを生成するケース
//
// **Abstract Factory が適している場合**:
// - GUIライブラリ（WindowsButton + WindowsScrollbar, MacButton + MacScrollbar）
// - データベース接続（Connection + Command + Transaction のセット）
// - テーマシステム（LightButton + LightPanel, DarkButton + DarkPanel）
//
// ## このパターンを使うべき場合
//
// 1. **関連するオブジェクトの集合を一貫して生成したい場合**
//    - GUIライブラリ（Windows/Mac/Linux用の各種ウィジェット）
//    - データベース接続（Connection、Command、Transaction等）
//    - ゲームの文明システム（各文明の戦士、建物、ユニット等）
//
// 2. **製品ファミリーを切り替えたい場合**
//    - テーマシステム（Light/Darkテーマで各コンポーネント）
//    - 環境の切り替え（開発/ステージング/本番環境）
//
// 3. **製品間の一貫性を保証したい場合**
//    - 異なるファミリーの製品を混在させたくない
//    - 例：WindowsのボタンとMacのスクロールバーが混在するのを防ぐ
//
// ## 利点
//
// - **一貫性**: 関連製品が確実に同じファミリーから生成される
// - **分離**: クライアントコードが具体的な製品クラスから分離される
// - **拡張性**: 新しい製品ファミリーの追加が容易
// - **単一責任の原則**: 製品の生成ロジックが1箇所に集約される
//
// ## 欠点
//
// - **複雑性**: 多数のインターフェースとクラスが必要
// - **拡張の難しさ**: 新しい種類の製品を追加する場合、
//   すべてのファクトリーを変更する必要がある
//
// ## 実装例：ゲームの文明システム
//
// ```rust
// // 日本の文明でユニットと建物を生成
// let japanese_factory = JapaneseFactory::new();
// let warrior = japanese_factory.create_warrior();
// let building = japanese_factory.create_building();
// ```

/// 戦士の共通インターフェース
///
/// 各文明の戦士が実装すべきトレイト。
/// 文明ごとに異なる名前や武器を持つ。
pub trait Warrior {
    fn name(&self) -> &str;
    fn weapon(&self) -> &str;
}

/// 建物の共通インターフェース
///
/// 各文明の建物が実装すべきトレイト。
/// 文明ごとに異なる名前や説明を持つ。
pub trait Building {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
}

/// 文明ファクトリーのインターフェース
///
/// Abstract Factoryパターンの核となるトレイト。
/// 各文明は、このトレイトを実装することで、
/// 関連する製品（戦士と建物）を一貫して生成できる。
///
/// ## トレイトオブジェクトとしての使用
///
/// このトレイトは`Box<dyn CivilizationFactory>`として使用できるため、
/// 実行時に動的にファクトリーを選択できます。
///
/// ```rust
/// let factory: Box<dyn CivilizationFactory> = Box::new(JapaneseFactory::new());
/// let warrior = factory.create_warrior();
/// ```
pub trait CivilizationFactory {
    /// この文明の戦士を生成
    fn create_warrior(&self) -> Box<dyn Warrior>;

    /// この文明の建物を生成
    fn create_building(&self) -> Box<dyn Building>;
}

// ========================================
// 日本の文明
// ========================================

/// 日本の戦士（侍）
pub struct Samurai;

impl Warrior for Samurai {
    fn name(&self) -> &str {
        "侍"
    }

    fn weapon(&self) -> &str {
        "刀"
    }
}

/// 日本の建物（城）
pub struct JapaneseCastle;

impl Building for JapaneseCastle {
    fn name(&self) -> &str {
        "城"
    }

    fn description(&self) -> &str {
        "防御力の高い日本の城"
    }
}

/// 日本の文明ファクトリー
///
/// 日本の戦士（侍）と建物（城）を生成する。
/// このファクトリーから生成される製品は、
/// すべて日本の文明に関連したものになる。
pub struct JapaneseFactory;

impl JapaneseFactory {
    pub fn new() -> Self {
        Self
    }
}

impl Default for JapaneseFactory {
    fn default() -> Self {
        Self::new()
    }
}

impl CivilizationFactory for JapaneseFactory {
    fn create_warrior(&self) -> Box<dyn Warrior> {
        Box::new(Samurai)
    }

    fn create_building(&self) -> Box<dyn Building> {
        Box::new(JapaneseCastle)
    }
}

// ========================================
// 西洋の文明
// ========================================

/// 西洋の戦士（騎士）
pub struct Knight;

impl Warrior for Knight {
    fn name(&self) -> &str {
        "騎士"
    }

    fn weapon(&self) -> &str {
        "剣と盾"
    }
}

/// 西洋の建物（城塞）
pub struct WesternCastle;

impl Building for WesternCastle {
    fn name(&self) -> &str {
        "城塞"
    }

    fn description(&self) -> &str {
        "堅固な石造りの城塞"
    }
}

/// 西洋の文明ファクトリー
///
/// 西洋の戦士（騎士）と建物（城塞）を生成する。
/// このファクトリーから生成される製品は、
/// すべて西洋の文明に関連したものになる。
pub struct WesternFactory;

impl WesternFactory {
    pub fn new() -> Self {
        Self
    }
}

impl Default for WesternFactory {
    fn default() -> Self {
        Self::new()
    }
}

impl CivilizationFactory for WesternFactory {
    fn create_warrior(&self) -> Box<dyn Warrior> {
        Box::new(Knight)
    }

    fn create_building(&self) -> Box<dyn Building> {
        Box::new(WesternCastle)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_japanese_factory_creates_japanese_units() {
        // 日本の文明ファクトリーを作成
        let factory = JapaneseFactory::new();

        // 日本の戦士を生成
        let warrior = factory.create_warrior();

        // 日本の戦士であることを確認
        assert_eq!(warrior.name(), "侍");
        assert_eq!(warrior.weapon(), "刀");
    }

    #[test]
    fn test_japanese_factory_creates_japanese_buildings() {
        // 日本の文明ファクトリーを作成
        let factory = JapaneseFactory::new();

        // 日本の建物を生成
        let building = factory.create_building();

        // 日本の建物であることを確認
        assert_eq!(building.name(), "城");
        assert_eq!(building.description(), "防御力の高い日本の城");
    }

    #[test]
    fn test_western_factory_creates_western_units() {
        // 西洋の文明ファクトリーを作成
        let factory = WesternFactory::new();

        // 西洋の戦士を生成
        let warrior = factory.create_warrior();

        // 西洋の戦士であることを確認
        assert_eq!(warrior.name(), "騎士");
        assert_eq!(warrior.weapon(), "剣と盾");
    }

    #[test]
    fn test_western_factory_creates_western_buildings() {
        // 西洋の文明ファクトリーを作成
        let factory = WesternFactory::new();

        // 西洋の建物を生成
        let building = factory.create_building();

        // 西洋の建物であることを確認
        assert_eq!(building.name(), "城塞");
        assert_eq!(building.description(), "堅固な石造りの城塞");
    }

    #[test]
    fn test_consistency_within_factory() {
        // 同じファクトリーから生成されたユニットと建物は同じ文明のもの
        let japanese_factory = JapaneseFactory::new();
        let warrior = japanese_factory.create_warrior();
        let building = japanese_factory.create_building();

        // 両方とも日本の要素であることを確認
        assert!(warrior.name().contains("侍"));
        assert!(building.name().contains("城"));

        let western_factory = WesternFactory::new();
        let warrior = western_factory.create_warrior();
        let building = western_factory.create_building();

        // 両方とも西洋の要素であることを確認
        assert!(warrior.name().contains("騎士"));
        assert!(building.name().contains("城塞"));
    }

    #[test]
    fn test_factory_trait_allows_runtime_selection() {
        // 実行時にファクトリーを選択できることを確認
        let factories: Vec<Box<dyn CivilizationFactory>> = vec![
            Box::new(JapaneseFactory::new()),
            Box::new(WesternFactory::new()),
        ];

        // 各ファクトリーから戦士を生成
        let warriors: Vec<_> = factories.iter().map(|f| f.create_warrior()).collect();

        // 2つの異なる戦士が生成されたことを確認
        assert_eq!(warriors.len(), 2);
        assert_ne!(warriors[0].name(), warriors[1].name());
    }

    #[test]
    fn test_multiple_units_from_same_factory() {
        // 同じファクトリーから複数のユニットを生成
        let factory = JapaneseFactory::new();

        let warrior1 = factory.create_warrior();
        let warrior2 = factory.create_warrior();

        // 同じタイプの戦士が生成される
        assert_eq!(warrior1.name(), warrior2.name());
        assert_eq!(warrior1.weapon(), warrior2.weapon());
    }

    #[test]
    fn test_different_factories_produce_different_products() {
        // 異なるファクトリーは異なる製品を生成する
        let japanese_factory = JapaneseFactory::new();
        let western_factory = WesternFactory::new();

        let japanese_warrior = japanese_factory.create_warrior();
        let western_warrior = western_factory.create_warrior();

        // 戦士の名前が異なることを確認
        assert_ne!(japanese_warrior.name(), western_warrior.name());

        // 武器が異なることを確認
        assert_ne!(japanese_warrior.weapon(), western_warrior.weapon());

        let japanese_building = japanese_factory.create_building();
        let western_building = western_factory.create_building();

        // 建物の名前が異なることを確認
        assert_ne!(japanese_building.name(), western_building.name());
    }
}
