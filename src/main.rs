use design_patterns::{
    builder::HouseBuilder,
    factory::{ArcherFactory, CharacterFactory, MageFactory, WarriorFactory},
    singleton,
};

fn main() {
    demo_singleton();
    demo_factory();
    demo_builder();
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
