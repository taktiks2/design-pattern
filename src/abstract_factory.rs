// Abstract Factoryパターン（Abstract Factory Pattern）
//
// ## 概要
// Abstract Factoryパターンは、関連するオブジェクトの集合を、
// その具体的なクラスを指定せずに生成するためのインターフェースを提供する
// 生成に関するデザインパターンです。
//
// Factory Methodパターンとの違い：
// - Factory Method: 1つの製品を生成
// - Abstract Factory: 関連する複数の製品を一貫して生成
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
        let warriors: Vec<_> = factories
            .iter()
            .map(|f| f.create_warrior())
            .collect();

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
