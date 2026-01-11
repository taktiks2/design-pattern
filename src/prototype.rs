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
