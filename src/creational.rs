//! 生成パターン（Creational Patterns）
//!
//! このモジュールには、オブジェクトの生成に関するデザインパターンが含まれています。
//!
//! ## 含まれるパターン
//!
//! - **Singleton**: プログラム全体で唯一のインスタンスを保証
//! - **Factory Method**: 単一の製品タイプを生成
//! - **Abstract Factory**: 関連する複数の製品を一貫して生成
//! - **Builder**: 複雑なオブジェクトを段階的に構築
//! - **Prototype**: 既存のオブジェクトを複製して新しいオブジェクトを生成

pub mod abstract_factory;
pub mod builder;
pub mod factory;
pub mod prototype;
pub mod singleton;

use abstract_factory::{CivilizationFactory, JapaneseFactory, WesternFactory};
use builder::HouseBuilder;
use factory::{ArcherFactory, CharacterFactory, MageFactory, WarriorFactory};
use prototype::Enemy;

/// すべての生成パターンのデモを実行
pub fn run_all_demos() {
    demo_singleton();
    demo_factory();
    demo_abstract_factory();
    demo_builder();
    demo_prototype();
}

/// Singletonパターンのデモ
pub fn demo_singleton() {
    println!("=== Singletonパターンのデモ ===\n");

    // 最初のアクセス（インスタンス生成）
    println!("1. 初回のinstance()呼び出し:");
    let config1 = singleton::AppConfig::instance();
    config1.show_config();

    println!("\n2. 2回目のinstance()呼び出し:");
    let config2 = singleton::AppConfig::instance();

    // 同一のインスタンスであることを確認
    println!("\n同じインスタンス? {}", std::ptr::eq(config1, config2));

    // 設定値へのアクセス
    println!("\n3. 設定値へのアクセス:");
    println!("  アプリ名: {}", config1.app_name());
    println!("  バージョン: {}", config1.version());
    println!("  最大接続数: {}", config1.max_connections());
    println!(
        "  デバッグモード: {}",
        if config1.is_debug_mode() { "ON" } else { "OFF" }
    );
    println!("  環境: {:?}", config1.environment());

    println!("\n✓ Singletonパターンにより、アプリケーション全体で同じ設定を共有できました");
}

/// Factory Methodパターンのデモ
pub fn demo_factory() {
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

/// Abstract Factoryパターンのデモ
pub fn demo_abstract_factory() {
    println!("\n\n=== Abstract Factoryパターンのデモ ===\n");

    // 日本の文明でゲームを開始
    println!("1. 日本の文明を選択:");
    let japanese_factory = JapaneseFactory::new();

    let warrior = japanese_factory.create_warrior();
    let building = japanese_factory.create_building();

    println!("  戦士: {}", warrior.name());
    println!("    武器: {}", warrior.weapon());
    println!("  建物: {}", building.name());
    println!("    説明: {}", building.description());

    // 西洋の文明でゲームを開始
    println!("\n2. 西洋の文明を選択:");
    let western_factory = WesternFactory::new();

    let warrior = western_factory.create_warrior();
    let building = western_factory.create_building();

    println!("  戦士: {}", warrior.name());
    println!("    武器: {}", warrior.weapon());
    println!("  建物: {}", building.name());
    println!("    説明: {}", building.description());

    // 動的にファクトリーを選択
    println!("\n3. 実行時に文明を選択:");
    let factories: Vec<Box<dyn CivilizationFactory>> = vec![
        Box::new(JapaneseFactory::new()),
        Box::new(WesternFactory::new()),
    ];

    for (i, factory) in factories.iter().enumerate() {
        let civilization = if i == 0 { "日本" } else { "西洋" };
        println!("\n  {}の文明:", civilization);

        let warrior = factory.create_warrior();
        let building = factory.create_building();

        println!("    戦士: {} (武器: {})", warrior.name(), warrior.weapon());
        println!("    建物: {} ({})", building.name(), building.description());
    }

    println!("\n✓ Abstract Factoryパターンにより、関連する製品を一貫して生成できました");
    println!("  - 各文明のファクトリーは、その文明に対応した戦士と建物を生成");
    println!("  - 実行時にファクトリーを切り替えることで、異なる文明を選択可能");
}

/// Builderパターンのデモ
pub fn demo_builder() {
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
fn print_house_info(house: &builder::House) {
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
pub fn demo_prototype() {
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
