// Prototypeパターン（Prototype Pattern）
//
// ## 概要
// Prototypeパターンは、既存のオブジェクトを複製（クローン）することで
// 新しいオブジェクトを生成する生成に関するデザインパターンです。
// オブジェクトの作成コストが高い場合や、似たようなオブジェクトを
// 大量に作成する必要がある場合に有用です。
//
// ## このパターンを使うべき場合
//
// 1. **オブジェクトの作成コストが高い場合**
//    - データベースから読み込む必要がある
//    - ネットワーク経由でデータを取得する
//    - 複雑な初期化処理が必要
//
// 2. **類似したオブジェクトを大量に作成する場合**
//    - 基本的な設定は同じで、一部のパラメータだけが異なる
//    - テンプレートとなるオブジェクトから派生させたい
//
// 3. **動的に型を決定したい場合**
//    - 実行時にどの型のオブジェクトを作成するか決める
//    - クラスに依存せずにオブジェクトを生成したい
//
// 4. **オブジェクトの状態を保存・復元したい場合**
//    - スナップショット機能
//    - Undo/Redo機能
//
// ## 利点
//
// - **パフォーマンス向上**: 複雑な初期化を避けられる
// - **柔軟性**: 実行時に動的にオブジェクトを追加・削除できる
// - **コードの簡素化**: 複雑な初期化ロジックを隠蔽できる
// - **独立性**: クローンは元のオブジェクトから独立している
//
// ## 欠点
//
// - **循環参照**: 循環参照を持つオブジェクトのクローンは複雑
// - **深いコピー**: deep copyの実装が必要な場合がある
// - **メモリ使用量**: 大きなオブジェクトのコピーはメモリを消費
//
// ## 使用例
//
// ```rust
// // ベースとなる敵キャラクターを作成
// let base_enemy = Enemy::new("ゴブリン", 100, 10);
//
// // 複製して配置
// let enemy1 = base_enemy.clone();
// let mut enemy2 = base_enemy.clone();
//
// // 一部のパラメータを変更
// enemy2.set_position(10, 20);
// ```
//
// ## 実装のポイント
//
// - Rustでは`Clone`トレイトを実装することで実現
// - `#[derive(Clone)]`で自動実装可能
// - カスタムクローンロジックが必要な場合は手動実装
// - Deep copyが必要な場合は内部のフィールドもクローン
//
// ## RustにおけるPrototypeパターンの利点
//
// Rustの`Clone`トレイトは、他の言語と比較してPrototypeパターンの実装を
// 非常に簡単かつ安全にします。
//
// ### 1. 自動実装が可能
// ```rust
// #[derive(Clone)]  // これだけでCloneが実装される
// pub struct Enemy {
//     name: String,
//     equipment: Vec<String>,
// }
// ```
//
// ### 2. Deep Copyが自動的に行われる
// - `String`や`Vec<T>`などの標準型は、すでに`Clone`を実装
// - `#[derive(Clone)]`は全フィールドに対して再帰的に`clone()`を呼ぶ
// - プログラマが手動でdeep copyロジックを書く必要がない
//
// ### 3. 型安全性とコンパイル時チェック
// - コンパイル時にClone可能かチェックされる
// - 実行時エラーが発生しにくい
// - 所有権システムにより、クローンの独立性が保証される
//
// ## 他の言語との比較
//
// ### Java
// ```java
// public class Enemy implements Cloneable {
//     private String name;
//     private List<String> equipment;
//
//     @Override
//     public Enemy clone() {
//         try {
//             Enemy cloned = (Enemy) super.clone();
//             // デフォルトはshallow copyなので、手動でdeep copyが必要
//             cloned.equipment = new ArrayList<>(this.equipment);
//             return cloned;
//         } catch (CloneNotSupportedException e) {
//             throw new RuntimeException(e);
//         }
//     }
// }
// ```
// - デフォルトは**shallow copy**
// - Deep copyは手動実装が必要
// - 例外処理が必要
//
// ### C++
// ```cpp
// class Enemy {
// private:
//     std::string name;
//     std::vector<std::string> equipment;
//
// public:
//     // コピーコンストラクタを手動実装
//     Enemy(const Enemy& other)
//         : name(other.name),
//           equipment(other.equipment) {
//     }
// };
// ```
// - コピーコンストラクタの実装が必要
// - 複雑なケースでは手動でdeep copyを実装
//
// ### Python
// ```python
// import copy
//
// class Enemy:
//     def __init__(self, name, equipment):
//         self.name = name
//         self.equipment = equipment
//
// # shallow copy
// enemy2 = copy.copy(enemy1)
//
// # deep copyが必要な場合
// enemy2 = copy.deepcopy(enemy1)
// ```
// - `copy`と`deepcopy`を使い分ける必要がある
// - 動的型付けのため、実行時エラーの可能性
//
// ## 注意が必要なケース
//
// Rustでもすべてが自動というわけではありません。
// 参照カウント型（`Rc`、`Arc`）を使う場合：
//
// ```rust
// use std::rc::Rc;
//
// #[derive(Clone)]
// struct Enemy {
//     name: String,
//     // Rc<T>のcloneは参照カウントを増やすだけ（shallow copy）
//     shared_data: Rc<Vec<String>>,
// }
// ```
//
// この場合、カスタムクローンロジックが必要：
//
// ```rust
// impl Clone for Enemy {
//     fn clone(&self) -> Self {
//         Self {
//             name: self.name.clone(),
//             // 新しいRcを作成してdeep copy
//             shared_data: Rc::new((*self.shared_data).clone()),
//         }
//     }
// }
// ```
//
// ## まとめ
//
// ✅ Rustは他の言語に比べてPrototypeパターンが簡単
// - `#[derive(Clone)]`で自動実装
// - 標準型のdeep copyが自動
// - コンパイル時の型チェック
// - 所有権システムによる独立性の保証
//
// ただし、参照カウント型や特殊なケースでは、
// カスタム実装が必要になることもあります。

/// ゲームの敵キャラクターを表す構造体
///
/// Prototypeパターンの例として、敵キャラクターのクローンを作成できる。
/// `Clone`トレイトを実装することで、既存の敵から新しい敵を複製できる。
#[derive(Clone, Debug)]
pub struct Enemy {
    name: String,
    health: i32,
    attack_power: i32,
    position: Option<(i32, i32)>,
    equipment: Vec<String>,
}

impl Enemy {
    /// 新しい敵キャラクターを作成
    pub fn new(name: String, health: i32, attack_power: i32) -> Self {
        Self {
            name,
            health,
            attack_power,
            position: None,
            equipment: Vec::new(),
        }
    }

    /// 敵の名前を取得
    pub fn name(&self) -> &str {
        &self.name
    }

    /// 敵の体力を取得
    pub fn health(&self) -> i32 {
        self.health
    }

    /// 敵の攻撃力を取得
    pub fn attack_power(&self) -> i32 {
        self.attack_power
    }

    /// 敵の体力を設定
    pub fn set_health(&mut self, health: i32) {
        self.health = health;
    }

    /// 敵の位置を取得
    pub fn position(&self) -> (i32, i32) {
        self.position.unwrap_or((0, 0))
    }

    /// 敵の位置を設定
    pub fn set_position(&mut self, x: i32, y: i32) {
        self.position = Some((x, y));
    }

    /// 装備を追加
    pub fn add_equipment(&mut self, item: String) {
        self.equipment.push(item);
    }

    /// 装備のリストを取得
    pub fn equipment(&self) -> &Vec<String> {
        &self.equipment
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_clone_enemy() {
        // ベースとなる敵キャラクターを作成
        let base_enemy = Enemy::new("ゴブリン".to_string(), 100, 10);

        // クローンを作成
        let cloned_enemy = base_enemy.clone();

        // 値が同じであることを確認
        assert_eq!(base_enemy.name(), cloned_enemy.name());
        assert_eq!(base_enemy.health(), cloned_enemy.health());
        assert_eq!(base_enemy.attack_power(), cloned_enemy.attack_power());
    }

    #[test]
    fn test_clone_independence() {
        // ベースとなる敵キャラクターを作成
        let base_enemy = Enemy::new("ゴブリン".to_string(), 100, 10);

        // クローンを作成して変更
        let mut cloned_enemy = base_enemy.clone();
        cloned_enemy.set_health(50);

        // 元のオブジェクトは変更されていないことを確認
        assert_eq!(base_enemy.health(), 100);
        assert_eq!(cloned_enemy.health(), 50);
    }

    #[test]
    fn test_clone_with_position() {
        // 位置情報を持つ敵キャラクターを作成
        let mut base_enemy = Enemy::new("オーク".to_string(), 150, 15);
        base_enemy.set_position(0, 0);

        // クローンを作成して位置を変更
        let mut enemy1 = base_enemy.clone();
        enemy1.set_position(10, 20);

        let mut enemy2 = base_enemy.clone();
        enemy2.set_position(30, 40);

        // それぞれが独立した位置を持つことを確認
        assert_eq!(base_enemy.position(), (0, 0));
        assert_eq!(enemy1.position(), (10, 20));
        assert_eq!(enemy2.position(), (30, 40));
    }

    #[test]
    fn test_clone_multiple_times() {
        // 1つのプロトタイプから複数のクローンを作成
        let prototype = Enemy::new("スライム".to_string(), 50, 5);

        let clone1 = prototype.clone();
        let clone2 = prototype.clone();
        let clone3 = prototype.clone();

        // すべてが同じ初期値を持つことを確認
        assert_eq!(clone1.health(), 50);
        assert_eq!(clone2.health(), 50);
        assert_eq!(clone3.health(), 50);

        // それぞれが独立していることを確認
        let mut modified_clone = clone1;
        modified_clone.set_health(25);

        assert_eq!(prototype.health(), 50);
        assert_eq!(clone2.health(), 50);
        assert_eq!(modified_clone.health(), 25);
    }

    #[test]
    fn test_clone_with_equipment() {
        // 装備を持つ敵キャラクターを作成
        let mut base_enemy = Enemy::new("騎士".to_string(), 200, 25);
        base_enemy.add_equipment("剣".to_string());
        base_enemy.add_equipment("盾".to_string());

        // クローンを作成
        let cloned_enemy = base_enemy.clone();

        // 装備がコピーされていることを確認
        assert_eq!(base_enemy.equipment().len(), 2);
        assert_eq!(cloned_enemy.equipment().len(), 2);
        assert!(cloned_enemy.equipment().contains(&"剣".to_string()));
        assert!(cloned_enemy.equipment().contains(&"盾".to_string()));
    }

    #[test]
    fn test_deep_copy_equipment() {
        // Deep copyのテスト：クローン後の変更が元に影響しないこと
        let mut base_enemy = Enemy::new("戦士".to_string(), 180, 20);
        base_enemy.add_equipment("斧".to_string());

        let mut cloned_enemy = base_enemy.clone();
        cloned_enemy.add_equipment("兜".to_string());

        // クローンへの変更が元のオブジェクトに影響しないことを確認
        assert_eq!(base_enemy.equipment().len(), 1);
        assert_eq!(cloned_enemy.equipment().len(), 2);
    }
}
