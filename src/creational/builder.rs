// Builderパターン（Builder Pattern）
//
// ## 概要
// Builderパターンは、複雑なオブジェクトの構築プロセスをその表現から分離し、
// 同じ構築プロセスで異なる表現を作成できるようにする生成に関するデザインパターンです。
//
// ## このパターンを使うべき場合
//
// 1. **多数のコンストラクタ引数がある場合**
//    - 4つ以上のパラメータを持つオブジェクトを作成する際に有用
//    - コンストラクタの引数が多すぎると可読性が低下する問題を解決
//
// 2. **オプショナルなパラメータが多い場合**
//    - すべての組み合わせのコンストラクタを作成するのは非現実的
//    - 必要なパラメータだけを指定できる柔軟性が必要
//
// 3. **オブジェクトの構築が複数ステップで行われる場合**
//    - オブジェクトの構築に段階的なプロセスが必要
//    - 各ステップで異なる設定を行う必要がある
//
// 4. **不変オブジェクト（immutable object）を作成したい場合**
//    - 一度作成されたら変更できないオブジェクトを構築
//    - すべての値が設定された後にオブジェクトを生成
//
// ## 利点
//
// - **可読性の向上**: メソッドチェーンにより、どの値を設定しているか明確
// - **柔軟性**: 必要なパラメータだけを設定できる
// - **不変性**: 構築後のオブジェクトを不変にできる
// - **段階的構築**: 複雑なオブジェクトを段階的に構築できる
// - **デフォルト値**: 設定されなかったパラメータにデフォルト値を使用
// - **エラーの削減**: 引数の順序間違いなどのエラーを防げる
//
// ## 欠点
//
// - **コード量の増加**: Builderクラスの実装が必要
// - **メモリオーバーヘッド**: 構築時に一時的なBuilderオブジェクトが必要
// - **単純なオブジェクトには過剰**: パラメータが少ない場合は不要
//
// ## 使用例
//
// ```rust
// // シンプルな家
// let house = HouseBuilder::new()
//     .windows(4)
//     .doors(2)
//     .rooms(3)
//     .build();
//
// // 豪華な家
// let luxury_house = HouseBuilder::new()
//     .windows(10)
//     .doors(4)
//     .rooms(8)
//     .garage(true)
//     .swimming_pool(true)
//     .garden(true)
//     .build();
// ```
//
// ## 実装のポイント
//
// - Builderメソッドは`self`を消費して返すことでメソッドチェーンを実現
// - `build()`メソッドで最終的なオブジェクトを生成
// - デフォルト値を持つ`new()`メソッドでBuilderを初期化
//
// ## 実世界での使用例: Bevyゲームエンジン
//
// Bevyゲームエンジンは、Builderパターンを設計思想の中核として採用しています。
// 以下は主な使用例です：
//
// ### 1. App Builder - アプリケーション構築
// ```rust
// use bevy::prelude::*;
//
// fn main() {
//     App::new()
//         .add_plugins(DefaultPlugins)      // プラグイン追加
//         .add_systems(Startup, setup)      // 起動時システム
//         .add_systems(Update, movement)    // 更新システム
//         .insert_resource(GameState::default()) // リソース追加
//         .run(); // ビルド完了・実行
// }
// ```
//
// ### 2. Entity Builder - エンティティ（ゲームオブジェクト）構築
// ```rust
// fn spawn_player(mut commands: Commands) {
//     commands
//         .spawn(SpriteBundle {
//             sprite: Sprite {
//                 color: Color::rgb(0.0, 1.0, 0.0),
//                 ..default()
//             },
//             ..default()
//         })
//         .insert(Player)
//         .insert(Health(100))
//         .insert(Transform::from_xyz(0.0, 0.0, 0.0));
// }
// ```
//
// ### 3. UI Builder - ユーザーインターフェース構築
// ```rust
// fn setup_ui(mut commands: Commands) {
//     commands
//         .spawn(NodeBundle {
//             style: Style {
//                 width: Val::Percent(100.0),
//                 height: Val::Percent(100.0),
//                 ..default()
//             },
//             ..default()
//         })
//         .with_children(|parent| {
//             parent.spawn(TextBundle::from_section(
//                 "Hello Bevy!",
//                 TextStyle {
//                     font_size: 40.0,
//                     color: Color::WHITE,
//                     ..default()
//                 },
//             ));
//         });
// }
// ```
//
// ### Bevyで Builderパターンが重要な理由
//
// 1. **柔軟な構成**: ゲームごとに必要な機能だけを追加できる
// 2. **可読性**: どの機能を追加しているか一目瞭然
// 3. **拡張性**: プラグインシステムと相性が良い
// 4. **型安全性**: コンパイル時に設定ミスを検出
// 5. **段階的構築**: 複雑なゲームオブジェクトを段階的に組み立てられる
//
// Bevyは「Builderパターンの教科書」と言えるほど、
// このパターンを効果的に活用しているゲームエンジンです。

/// 複雑なオブジェクト（House）を段階的に構築するためのBuilderパターン
pub struct House {
    windows: u32,
    doors: u32,
    rooms: u32,
    has_garage: bool,
    has_swimming_pool: bool,
    has_garden: bool,
}

impl House {
    pub fn windows(&self) -> u32 {
        self.windows
    }

    pub fn doors(&self) -> u32 {
        self.doors
    }

    pub fn rooms(&self) -> u32 {
        self.rooms
    }

    pub fn has_garage(&self) -> bool {
        self.has_garage
    }

    pub fn has_swimming_pool(&self) -> bool {
        self.has_swimming_pool
    }

    pub fn has_garden(&self) -> bool {
        self.has_garden
    }
}

/// Houseオブジェクトを構築するためのBuilder
pub struct HouseBuilder {
    windows: u32,
    doors: u32,
    rooms: u32,
    has_garage: bool,
    has_swimming_pool: bool,
    has_garden: bool,
}

impl HouseBuilder {
    /// 新しいBuilderインスタンスを作成（デフォルト値で初期化）
    pub fn new() -> Self {
        Self {
            windows: 0,
            doors: 0,
            rooms: 0,
            has_garage: false,
            has_swimming_pool: false,
            has_garden: false,
        }
    }

    /// 窓の数を設定
    pub fn windows(mut self, count: u32) -> Self {
        self.windows = count;
        self
    }

    /// ドアの数を設定
    pub fn doors(mut self, count: u32) -> Self {
        self.doors = count;
        self
    }

    /// 部屋の数を設定
    pub fn rooms(mut self, count: u32) -> Self {
        self.rooms = count;
        self
    }

    /// ガレージの有無を設定
    pub fn garage(mut self, has: bool) -> Self {
        self.has_garage = has;
        self
    }

    /// プールの有無を設定
    pub fn swimming_pool(mut self, has: bool) -> Self {
        self.has_swimming_pool = has;
        self
    }

    /// 庭の有無を設定
    pub fn garden(mut self, has: bool) -> Self {
        self.has_garden = has;
        self
    }

    /// Houseオブジェクトを構築
    pub fn build(self) -> House {
        House {
            windows: self.windows,
            doors: self.doors,
            rooms: self.rooms,
            has_garage: self.has_garage,
            has_swimming_pool: self.has_swimming_pool,
            has_garden: self.has_garden,
        }
    }
}

/// Defaultトレイトの実装
///
/// ## 役割
/// Rustの標準的な方法で「この型はデフォルト値を持つ」ことを明示する。
/// `HouseBuilder::default()`という形でBuilderを初期化できるようになる。
///
/// ## 初期値について
/// 実際の初期値は`new()`メソッド内で定義されている：
/// - windows: 0
/// - doors: 0
/// - rooms: 0
/// - has_garage: false
/// - has_swimming_pool: false
/// - has_garden: false
///
/// ## 使用例
/// ```rust
/// // new() と default() は同じ結果
/// let builder1 = HouseBuilder::new();
/// let builder2 = HouseBuilder::default();
///
/// // 設定しなかったフィールドはデフォルト値が使われる
/// let house = HouseBuilder::default()
///     .windows(4)  // windowsだけ設定
///     .build();    // 他のフィールドはデフォルト値
/// ```
impl Default for HouseBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_simple_house() {
        let house = HouseBuilder::new().windows(4).doors(2).rooms(3).build();

        assert_eq!(house.windows(), 4);
        assert_eq!(house.doors(), 2);
        assert_eq!(house.rooms(), 3);
        assert!(!house.has_garage());
        assert!(!house.has_swimming_pool());
        assert!(!house.has_garden());
    }

    #[test]
    fn test_build_luxury_house() {
        let house = HouseBuilder::new()
            .windows(10)
            .doors(4)
            .rooms(8)
            .garage(true)
            .swimming_pool(true)
            .garden(true)
            .build();

        assert_eq!(house.windows(), 10);
        assert_eq!(house.doors(), 4);
        assert_eq!(house.rooms(), 8);
        assert!(house.has_garage());
        assert!(house.has_swimming_pool());
        assert!(house.has_garden());
    }

    #[test]
    fn test_build_house_with_partial_features() {
        let house = HouseBuilder::new()
            .windows(6)
            .doors(3)
            .rooms(5)
            .garage(true)
            .build();

        assert_eq!(house.windows(), 6);
        assert_eq!(house.doors(), 3);
        assert_eq!(house.rooms(), 5);
        assert!(house.has_garage());
        assert!(!house.has_swimming_pool());
        assert!(!house.has_garden());
    }

    #[test]
    fn test_builder_default_values() {
        let house = HouseBuilder::new().build();

        assert_eq!(house.windows(), 0);
        assert_eq!(house.doors(), 0);
        assert_eq!(house.rooms(), 0);
        assert!(!house.has_garage());
        assert!(!house.has_swimming_pool());
        assert!(!house.has_garden());
    }

    #[test]
    fn test_builder_method_chaining() {
        // メソッドチェーンが正しく動作することを確認
        let house = HouseBuilder::new()
            .windows(5)
            .doors(2)
            .rooms(4)
            .garage(true)
            .swimming_pool(false)
            .garden(true)
            .build();

        assert_eq!(house.windows(), 5);
        assert_eq!(house.doors(), 2);
        assert_eq!(house.rooms(), 4);
        assert!(house.has_garage());
        assert!(!house.has_swimming_pool());
        assert!(house.has_garden());
    }
}
