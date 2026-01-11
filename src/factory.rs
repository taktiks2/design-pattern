/// Factoryパターンの例: ゲームキャラクター生成システム
///
/// GoFのFactory Methodパターンでは、オブジェクトの生成をサブクラスに委譲します。
/// これにより、生成するオブジェクトのクラスを変更する際に、
/// クライアントコードを変更する必要がなくなります。
///
/// ## Abstract Factoryパターンとの関係
///
/// Factory MethodとAbstract Factoryは、どちらも生成パターンですが目的が異なります：
///
/// ### Factory Method（このファイル）
/// - **1つの製品タイプ**を生成する
/// - 製品の種類（戦士、魔法使い、弓使い）は異なるが、すべて同じインターフェース（Character）
///
/// ```rust
/// // このファイルの例
/// pub trait CharacterFactory {
///     fn create_character(&self) -> Box<dyn Character>;  // 1つの製品
/// }
///
/// let warrior = WarriorFactory::new().create_character();
/// let mage = MageFactory::new().create_character();
/// // ↑ 異なるキャラクターだが、どちらもCharacterトレイトを実装
/// ```
///
/// ### Abstract Factory（abstract_factory.rs参照）
/// - **関連する複数の製品**を一貫して生成する
/// - 製品ファミリー（日本、西洋）ごとに、複数の関連製品（戦士、建物）を生成
///
/// ```rust
/// // Abstract Factoryの例
/// pub trait CivilizationFactory {
///     fn create_warrior(&self) -> Box<dyn Warrior>;   // 製品1
///     fn create_building(&self) -> Box<dyn Building>; // 製品2
/// }
///
/// let japanese = JapaneseFactory::new();
/// let samurai = japanese.create_warrior();  // 侍
/// let castle = japanese.create_building();  // 城
/// // ↑ 両方とも「日本」というファミリーから生成され、一貫性がある
/// ```
///
/// ### いつFactory Methodを使うべきか
///
/// - **単一の製品タイプ**を生成したい場合
/// - シンプルなファクトリーパターンで十分な場合
/// - 製品間の一貫性を気にしなくて良い場合
///
/// ### いつAbstract Factoryを使うべきか
///
/// - **関連する複数の製品**を生成したい場合
/// - 製品ファミリーの一貫性が重要な場合（WindowsのボタンとMacのスクロールバーが混在しないように）
/// - ファミリー全体を切り替えたい場合（テーマ、環境など）
///
/// ## Factoryパターンの本質的な利点：Open/Closed原則
///
/// このパターンは**拡張に対して開いており、変更に対して閉じている**というOCP原則を実現します：
///
/// ### ✅ 拡張に対して開いている
/// - 新しいキャラクタータイプ（例：Archer, Priest）を追加する際、
///   `Character`トレイトや既存のキャラクター実装を変更する必要がない
/// - 新しい構造体と対応するファクトリーを追加するだけで済む
///
/// ### ✅ 変更に対して閉じている
/// - 既存のコード（WarriorFactory, MageFactory）は変更されない
/// - `Character`トレイトのインターフェースは安定したまま
///
/// ### 例：新しいキャラクターの追加
/// ```rust
/// // 1. Characterトレイトは変更不要 ✓
/// pub struct Archer { level: u32 }
/// impl Character for Archer { ... }
///
/// // 2. 新しいファクトリーを追加するだけ
/// pub struct ArcherFactory;
/// impl CharacterFactory for ArcherFactory { ... }
/// ```
///
/// ### 注意点
/// - 各キャラクター固有のフィールド（例：WarriorのHP）追加は、トレイト変更不要
/// - **全キャラクター共通のメソッド**を追加する場合は、`Character`トレイトへの追加が必要
///   → その場合、すべての実装で新しいメソッドを実装する必要がある
///
/// ゲームキャラクターの共通インターフェース
pub trait Character {
    fn name(&self) -> &str;
    fn attack(&self) -> &str;
    fn level(&self) -> u32;
}

/// 戦士キャラクター
pub struct Warrior {
    level: u32,
}

impl Character for Warrior {
    fn name(&self) -> &str {
        "戦士"
    }

    fn attack(&self) -> &str {
        "剣で攻撃！"
    }

    fn level(&self) -> u32 {
        self.level
    }
}

/// 魔法使いキャラクター
pub struct Mage {
    level: u32,
}

impl Character for Mage {
    fn name(&self) -> &str {
        "魔法使い"
    }

    fn attack(&self) -> &str {
        "魔法で攻撃！"
    }

    fn level(&self) -> u32 {
        self.level
    }
}

/// 弓使いキャラクター
pub struct Archer {
    level: u32,
}

impl Character for Archer {
    fn name(&self) -> &str {
        "弓使い"
    }

    fn attack(&self) -> &str {
        "弓で攻撃！"
    }

    fn level(&self) -> u32 {
        self.level
    }
}

/// キャラクター生成のファクトリートレイト
///
/// # トレイトオブジェクトとポインタの使い分け
///
/// `Box<dyn Character>`を返り値にしている理由：
/// - 実行時に具体的な型（Warrior, Mage, Archer）が決まるため、
///   コンパイル時には型を特定できない
/// - `dyn Character`はトレイトオブジェクトで、サイズが不定
/// - そのため、ヒープに配置して`Box`で管理する
///
/// ## トレイトオブジェクトを扱う主な方法：
///
/// 1. **`&dyn Trait`** - 参照で扱う（一時的に渡すだけの場合）
///    ```rust
///    fn use_character(character: &dyn Character) { }
///    ```
///
/// 2. **`Box<dyn Trait>`** - 単一所有権（最も一般的）
///    ```rust
///    fn create() -> Box<dyn Character> { Box::new(Warrior { level: 1 }) }
///    ```
///
/// 3. **`Rc<dyn Trait>`** - 複数所有（シングルスレッド）
///    ```rust
///    let character: Rc<dyn Character> = Rc::new(Warrior { level: 1 });
///    let shared = character.clone();  // 参照カウント増加
///    ```
///
/// 4. **`Arc<dyn Trait>`** - 複数所有（マルチスレッド）
///    ```rust
///    let character: Arc<dyn Character> = Arc::new(Warrior { level: 1 });
///    thread::spawn(move || { character.name(); });  // スレッド安全
///    ```
///
/// 5. **`Arc<Mutex<dyn Trait>>`** - スレッド間で可変共有
///    ```rust
///    let character: Arc<Mutex<dyn Character>> = Arc::new(Mutex::new(Warrior { level: 1 }));
///    ```
pub trait CharacterFactory {
    fn create_character(&self) -> Box<dyn Character>;
    fn create_character_with_level(&self, level: u32) -> Box<dyn Character>;
}

/// 戦士を生成するファクトリー
pub struct WarriorFactory;

impl Default for WarriorFactory {
    fn default() -> Self {
        Self::new()
    }
}

impl WarriorFactory {
    pub fn new() -> Self {
        Self
    }
}

impl CharacterFactory for WarriorFactory {
    fn create_character(&self) -> Box<dyn Character> {
        Box::new(Warrior { level: 1 })
    }

    fn create_character_with_level(&self, level: u32) -> Box<dyn Character> {
        Box::new(Warrior { level })
    }
}

/// 魔法使いを生成するファクトリー
pub struct MageFactory;

impl Default for MageFactory {
    fn default() -> Self {
        Self::new()
    }
}

impl MageFactory {
    pub fn new() -> Self {
        Self
    }
}

impl CharacterFactory for MageFactory {
    fn create_character(&self) -> Box<dyn Character> {
        Box::new(Mage { level: 1 })
    }

    fn create_character_with_level(&self, level: u32) -> Box<dyn Character> {
        Box::new(Mage { level })
    }
}

/// 弓使いを生成するファクトリー
pub struct ArcherFactory;

impl Default for ArcherFactory {
    fn default() -> Self {
        Self::new()
    }
}

impl ArcherFactory {
    pub fn new() -> Self {
        Self
    }
}

impl CharacterFactory for ArcherFactory {
    fn create_character(&self) -> Box<dyn Character> {
        Box::new(Archer { level: 1 })
    }

    fn create_character_with_level(&self, level: u32) -> Box<dyn Character> {
        Box::new(Archer { level })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_warrior_creation() {
        // WarriorFactoryを使ってWarriorを生成
        let factory = WarriorFactory::new();
        let character = factory.create_character();

        // 名前が正しいことを確認
        assert_eq!(character.name(), "戦士");

        // 攻撃メッセージが正しいことを確認
        assert_eq!(character.attack(), "剣で攻撃！");
    }

    #[test]
    fn test_mage_creation() {
        // MageFactoryを使ってMageを生成
        let factory = MageFactory::new();
        let character = factory.create_character();

        // 名前が正しいことを確認
        assert_eq!(character.name(), "魔法使い");

        // 攻撃メッセージが正しいことを確認
        assert_eq!(character.attack(), "魔法で攻撃！");
    }

    #[test]
    fn test_archer_creation() {
        // ArcherFactoryを使ってArcherを生成
        let factory = ArcherFactory::new();
        let character = factory.create_character();

        // 名前が正しいことを確認
        assert_eq!(character.name(), "弓使い");

        // 攻撃メッセージが正しいことを確認
        assert_eq!(character.attack(), "弓で攻撃！");
    }

    #[test]
    fn test_factory_returns_correct_type() {
        // 各ファクトリーが異なるタイプのキャラクターを生成することを確認
        let warrior_factory = WarriorFactory::new();
        let mage_factory = MageFactory::new();

        let warrior = warrior_factory.create_character();
        let mage = mage_factory.create_character();

        // それぞれ異なる攻撃メッセージを持つことを確認
        assert_ne!(warrior.attack(), mage.attack());
    }

    #[test]
    fn test_character_level() {
        // キャラクターがレベル情報を持つことを確認
        let factory = WarriorFactory::new();
        let character = factory.create_character();

        // 初期レベルは1
        assert_eq!(character.level(), 1);
    }

    #[test]
    fn test_factory_with_level() {
        // レベル指定でキャラクターを生成
        let factory = WarriorFactory::new();
        let character = factory.create_character_with_level(10);

        // 指定したレベルでキャラクターが生成される
        assert_eq!(character.level(), 10);
        assert_eq!(character.name(), "戦士");
    }
}
