use design_patterns::{
    builder::HouseBuilder,
    factory::{ArcherFactory, CharacterFactory, MageFactory, WarriorFactory},
    prototype::Enemy,
    singleton,
};

fn main() {
    demo_singleton();
    demo_factory();
    demo_builder();
    demo_prototype();
}

/// Singletonパターンのデモ
fn demo_singleton() {
    println!("=== Singletonパターンのデモ ===\n");

    // 最初のアクセス（インスタンス生成）
    println!("1回目のinstance()呼び出し:");
    let manager1 = singleton::CardManager::instance();
    manager1.show_cards();

    println!("\n2回目のinstance()呼び出し:");
    let manager2 = singleton::CardManager::instance();

    // 同一のインスタンスであることを確認
    println!("\n同じインスタンス? {}", std::ptr::eq(manager1, manager2));

    println!("\nカード枚数: {}", manager1.count());
}

/// Factory Methodパターンのデモ
fn demo_factory() {
    println!("\n\n=== Factory Methodパターンのデモ ===\n");

    // 各ファクトリーを使ってキャラクターを生成
    let warrior_factory = WarriorFactory::new();
    let mage_factory = MageFactory::new();
    let archer_factory = ArcherFactory::new();

    println!("各ファクトリーでキャラクターを生成:");

    let warrior = warrior_factory.create_character();
    println!("\n{}を生成しました", warrior.name());
    println!("  レベル: {}", warrior.level());
    println!("  攻撃: {}", warrior.attack());

    let mage = mage_factory.create_character();
    println!("\n{}を生成しました", mage.name());
    println!("  レベル: {}", mage.level());
    println!("  攻撃: {}", mage.attack());

    let archer = archer_factory.create_character();
    println!("\n{}を生成しました", archer.name());
    println!("  レベル: {}", archer.level());
    println!("  攻撃: {}", archer.attack());

    // レベル指定でキャラクターを生成
    println!("\n\nレベル10の戦士を生成:");
    let high_level_warrior = warrior_factory.create_character_with_level(10);
    println!(
        "  {}: レベル{}",
        high_level_warrior.name(),
        high_level_warrior.level()
    );
    println!("  {}", high_level_warrior.attack());
}

/// Builderパターンのデモ
fn demo_builder() {
    println!("\n\n=== Builderパターンのデモ ===\n");

    // シンプルな家を構築
    println!("1. シンプルな家を構築:");
    let simple_house = HouseBuilder::new().windows(4).doors(2).rooms(3).build();

    print_house_info(&simple_house);

    // 豪華な家を構築
    println!("\n2. 豪華な家を構築:");
    let luxury_house = HouseBuilder::new()
        .windows(10)
        .doors(4)
        .rooms(8)
        .garage(true)
        .swimming_pool(true)
        .garden(true)
        .build();

    print_house_info(&luxury_house);

    // カスタマイズした家を構築
    println!("\n3. カスタマイズした家を構築（ガレージと庭付き）:");
    let custom_house = HouseBuilder::new()
        .windows(6)
        .doors(3)
        .rooms(5)
        .garage(true)
        .garden(true)
        .build();

    print_house_info(&custom_house);

    println!("\n✓ Builderパターンにより、柔軟に家をカスタマイズできました");
}

/// 家の情報を表示するヘルパー関数
fn print_house_info(house: &design_patterns::builder::House) {
    println!("  窓の数: {}", house.windows());
    println!("  ドアの数: {}", house.doors());
    println!("  部屋の数: {}", house.rooms());
    println!(
        "  ガレージ: {}",
        if house.has_garage() {
            "あり"
        } else {
            "なし"
        }
    );
    println!(
        "  プール: {}",
        if house.has_swimming_pool() {
            "あり"
        } else {
            "なし"
        }
    );
    println!(
        "  庭: {}",
        if house.has_garden() {
            "あり"
        } else {
            "なし"
        }
    );
}

/// Prototypeパターンのデモ
fn demo_prototype() {
    println!("\n\n=== Prototypeパターンのデモ ===\n");

    // ベースとなる敵キャラクターを作成
    println!("1. プロトタイプ（原型）となる敵を作成:");
    let goblin_prototype = Enemy::new("ゴブリン".to_string(), 100, 10);
    print_enemy_info(&goblin_prototype, "プロトタイプ");

    // プロトタイプから複数の敵をクローン
    println!("\n2. プロトタイプから複数の敵をクローン:");
    let mut goblin1 = goblin_prototype.clone();
    goblin1.set_position(10, 20);

    let mut goblin2 = goblin_prototype.clone();
    goblin2.set_position(30, 40);

    let mut goblin3 = goblin_prototype.clone();
    goblin3.set_position(50, 60);

    print_enemy_info(&goblin1, "ゴブリン1");
    print_enemy_info(&goblin2, "ゴブリン2");
    print_enemy_info(&goblin3, "ゴブリン3");

    // クローンの独立性を確認
    println!("\n3. クローンの独立性を確認:");
    println!("  ゴブリン1にダメージを与える...");
    goblin1.set_health(50);

    println!("  プロトタイプの体力: {}", goblin_prototype.health());
    println!("  ゴブリン1の体力: {} (変更された)", goblin1.health());
    println!("  ゴブリン2の体力: {} (影響なし)", goblin2.health());
    println!("\n  ✓ クローンは元のオブジェクトから独立しています");

    // 装備付きの敵をクローン
    println!("\n4. 装備付きの敵をクローン:");
    let mut knight_prototype = Enemy::new("騎士".to_string(), 200, 25);
    knight_prototype.add_equipment("剣".to_string());
    knight_prototype.add_equipment("盾".to_string());
    knight_prototype.set_position(0, 0);

    print_enemy_with_equipment(&knight_prototype, "騎士プロトタイプ");

    let mut knight_clone = knight_prototype.clone();
    knight_clone.set_position(100, 100);
    knight_clone.add_equipment("兜".to_string());

    print_enemy_with_equipment(&knight_clone, "騎士クローン");

    println!(
        "\n  プロトタイプの装備数: {}",
        knight_prototype.equipment().len()
    );
    println!(
        "  クローンの装備数: {} (独立してアイテムを追加)",
        knight_clone.equipment().len()
    );

    println!("\n✓ Prototypeパターンにより、複雑なオブジェクトを効率的に複製できました");
}

/// 敵の基本情報を表示するヘルパー関数
fn print_enemy_info(enemy: &Enemy, label: &str) {
    println!("  [{}]", label);
    println!("    名前: {}", enemy.name());
    println!("    体力: {}", enemy.health());
    println!("    攻撃力: {}", enemy.attack_power());
    let (x, y) = enemy.position();
    println!("    位置: ({}, {})", x, y);
}

/// 敵の装備情報も含めて表示するヘルパー関数
fn print_enemy_with_equipment(enemy: &Enemy, label: &str) {
    println!("  [{}]", label);
    println!("    名前: {}", enemy.name());
    println!("    体力: {}", enemy.health());
    println!("    攻撃力: {}", enemy.attack_power());
    let (x, y) = enemy.position();
    println!("    位置: ({}, {})", x, y);
    println!("    装備: {:?}", enemy.equipment());
}
