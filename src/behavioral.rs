//! 振る舞いパターン（Behavioral Patterns）
//!
//! このモジュールには、オブジェクト間の責任分担や相互作用に関するデザインパターンが含まれています。
//!
//! ## 含まれるパターン
//!
//! - **Chain of Responsibility**: 複数のオブジェクトに処理のチャンスを与え、チェーンを伝って処理
//! - **Command**: リクエストをオブジェクトとしてカプセル化
//! - **Interpreter**: 言語の文法を定義し、文を解釈
//! - **Iterator**: コレクションの要素に順次アクセス
//! - **Mediator**: オブジェクト間の相互作用をカプセル化
//! - **Memento**: オブジェクトの状態を保存し、後で復元
//! - **Observer**: 状態変化を依存オブジェクトに自動通知
//! - **State**: 内部状態に応じて振る舞いを変更
//! - **Strategy**: アルゴリズムをカプセル化して交換可能にする
//! - **Template Method**: アルゴリズムの骨組みを定義し、一部をサブクラスに委譲
//! - **Visitor**: データ構造と処理を分離

pub mod chain_of_responsibility;
pub mod command;
pub mod interpreter;
pub mod iterator;
pub mod mediator;
pub mod memento;
pub mod observer;
pub mod state;
pub mod strategy;
pub mod template_method;
pub mod visitor;

/// すべての振る舞いパターンのデモを実行
pub fn run_all_demos() {
    demo_strategy();
    demo_observer();
    demo_command();
    demo_state();
    demo_template_method();
    demo_iterator();
    demo_chain_of_responsibility();
    demo_mediator();
    demo_memento();
    demo_visitor();
    demo_interpreter();
}

/// Chain of Responsibilityパターンのデモ
pub fn demo_chain_of_responsibility() {
    use chain_of_responsibility::{
        ErrorLogger, InfoLogger, Level1Support, Level2Support, LogLevel, Logger, ManagerSupport,
        Request, SupportHandler, WarningLogger,
    };

    println!("=== Chain of Responsibilityパターンのデモ ===\n");

    println!("1. サポートチェーン:");

    // チェーンを構築
    let mut level1 = Level1Support::new();
    let mut level2 = Level2Support::new();
    let manager = ManagerSupport::new();

    level2.set_next(Box::new(manager));
    level1.set_next(Box::new(level2));

    println!("\n  簡単な問題（優先度1）:");
    let request1 = Request::new("パスワードリセット".to_string(), 1);
    let result1 = level1.handle(request1);
    println!("  → {}", result1);

    println!("\n  中程度の問題（優先度2）:");
    let request2 = Request::new("アカウント復旧".to_string(), 2);
    let result2 = level1.handle(request2);
    println!("  → {}", result2);

    println!("\n  複雑な問題（優先度3）:");
    let request3 = Request::new("システム障害".to_string(), 3);
    let result3 = level1.handle(request3);
    println!("  → {}", result3);

    println!("\n2. ログチェーン:");

    let mut info = InfoLogger::new();
    let mut warning = WarningLogger::new();
    let error = ErrorLogger::new();

    warning.set_next(Box::new(error));
    info.set_next(Box::new(warning));

    println!("\n  INFOレベル:");
    let log1 = info.log("通常のメッセージ".to_string(), LogLevel::Info);
    println!("  → {}", log1);

    println!("\n  WARNINGレベル:");
    let log2 = info.log("警告メッセージ".to_string(), LogLevel::Warning);
    println!("  → {}", log2);

    println!("\n  ERRORレベル:");
    let log3 = info.log("エラーメッセージ".to_string(), LogLevel::Error);
    println!("  → {}", log3);

    println!(
        "\n✓ Chain of Responsibilityパターンにより、リクエストを適切なハンドラーに委譲できました"
    );
}

/// Commandパターンのデモ
pub fn demo_command() {
    use command::{
        Fan, FanHighCommand, FanOffCommand, Light, RemoteControl, TurnOffCommand, TurnOnCommand,
    };

    println!("=== Commandパターンのデモ ===\n");

    println!("1. リモコンで照明を操作:");
    let mut remote = RemoteControl::new();
    let light = Light::new();

    println!("  照明をオンにする:");
    remote.set_command(Box::new(TurnOnCommand::new(light.clone())));
    remote.press_button();

    println!("\n  照明をオフにする:");
    remote.set_command(Box::new(TurnOffCommand::new(light.clone())));
    remote.press_button();

    println!("\n  Undoボタンを押す（オフを取り消し）:");
    remote.press_undo();

    println!("\n2. リモコンで扇風機を操作:");
    let fan = Fan::new();

    println!("  扇風機を強風にする:");
    remote.set_command(Box::new(FanHighCommand::new(fan.clone())));
    remote.press_button();

    println!("\n  扇風機をオフにする:");
    remote.set_command(Box::new(FanOffCommand::new(fan.clone())));
    remote.press_button();

    println!("\n✓ Commandパターンにより、操作をオブジェクト化してUndo機能を実現できました");
}

/// Interpreterパターンのデモ
pub fn demo_interpreter() {
    use interpreter::{
        Add, AndExpression, BooleanConstant, BooleanExpression, Calculator, Expression, Multiply,
        Number, OrExpression, Subtract,
    };

    println!("=== Interpreterパターンのデモ ===\n");

    println!("1. 数式の評価:");

    println!("\n  単純な加算: 3 + 5");
    let expr1 = Add::new(Box::new(Number::new(3)), Box::new(Number::new(5)));
    println!("  結果: {}", expr1.interpret());

    println!("\n  乗算: 4 × 5");
    let expr2 = Multiply::new(Box::new(Number::new(4)), Box::new(Number::new(5)));
    println!("  結果: {}", expr2.interpret());

    println!("\n  複雑な式: (3 + 5) × 2");
    let add = Add::new(Box::new(Number::new(3)), Box::new(Number::new(5)));
    let expr3 = Multiply::new(Box::new(add), Box::new(Number::new(2)));
    println!("  結果: {}", expr3.interpret());

    println!("\n  ネスト: 10 - (3 + 2)");
    let inner_add = Add::new(Box::new(Number::new(3)), Box::new(Number::new(2)));
    let expr4 = Subtract::new(Box::new(Number::new(10)), Box::new(inner_add));
    println!("  結果: {}", expr4.interpret());

    println!("\n2. 論理式の評価:");

    println!("\n  AND式: true AND false");
    let and = AndExpression::new(
        Box::new(BooleanConstant::new(true)),
        Box::new(BooleanConstant::new(false)),
    );
    println!("  結果: {}", and.evaluate());

    println!("\n  OR式: true OR false");
    let or = OrExpression::new(
        Box::new(BooleanConstant::new(true)),
        Box::new(BooleanConstant::new(false)),
    );
    println!("  結果: {}", or.evaluate());

    println!("\n  複雑な式: (true AND true) OR false");
    let inner_and = AndExpression::new(
        Box::new(BooleanConstant::new(true)),
        Box::new(BooleanConstant::new(true)),
    );
    let complex_or = OrExpression::new(Box::new(inner_and), Box::new(BooleanConstant::new(false)));
    println!("  結果: {}", complex_or.evaluate());

    println!("\n3. 計算機の使用:");
    let calculator = Calculator::new();

    let calc_expr = Multiply::new(
        Box::new(Number::new(7)),
        Box::new(Add::new(Box::new(Number::new(3)), Box::new(Number::new(2)))),
    );

    println!("\n  式: 7 × (3 + 2)");
    let result = calculator.calculate(Box::new(calc_expr));
    println!("  結果: {}", result);

    println!("\n✓ Interpreterパターンにより、独自の言語や式を評価できました");
}

/// Iteratorパターンのデモ
pub fn demo_iterator() {
    use iterator::{Book, BookShelf, Playlist, Song};

    println!("=== Iteratorパターンのデモ ===\n");

    println!("1. 本棚の本を走査:");
    let mut shelf = BookShelf::new();
    shelf.add_book(Book::new("Rustプログラミング入門".to_string()));
    shelf.add_book(Book::new("デザインパターン".to_string()));
    shelf.add_book(Book::new("Clean Code".to_string()));
    shelf.add_book(Book::new("リファクタリング".to_string()));

    println!("\n  本棚の全ての本:");
    for (i, book) in shelf.iter().enumerate() {
        println!("    {}. {}", i + 1, book.title());
    }

    println!("\n  Rustに関する本のみ:");
    let rust_books: Vec<&str> = shelf
        .iter()
        .filter(|book| book.title().contains("Rust"))
        .map(|book| book.title())
        .collect();

    for book_title in rust_books {
        println!("    - {}", book_title);
    }

    println!("\n2. プレイリストの曲を走査:");
    let mut playlist = Playlist::new("お気に入り".to_string());
    playlist.add_song(Song::new("Song A".to_string(), "Artist 1".to_string()));
    playlist.add_song(Song::new("Song B".to_string(), "Artist 2".to_string()));
    playlist.add_song(Song::new("Song C".to_string(), "Artist 3".to_string()));

    println!("\n  プレイリスト「{}」:", playlist.name());
    for song in playlist.iter() {
        println!("    ♪ {} - {}", song.title(), song.artist());
    }

    println!(
        "\n✓ Iteratorパターンにより、コレクションの内部構造を隠蔽しながら要素にアクセスできました"
    );
}

/// Mediatorパターンのデモ
pub fn demo_mediator() {
    use mediator::{Aircraft, ChatRoom, ControlTower, User};
    use std::cell::RefCell;
    use std::rc::Rc;

    println!("=== Mediatorパターンのデモ ===\n");

    println!("1. チャットルーム:");
    let chatroom = Rc::new(RefCell::new(ChatRoom::new("開発チーム".to_string())));

    let alice = User::new("Alice".to_string(), chatroom.clone());
    let bob = User::new("Bob".to_string(), chatroom.clone());
    let charlie = User::new("Charlie".to_string(), chatroom.clone());

    chatroom.borrow_mut().register_user(alice.clone());
    chatroom.borrow_mut().register_user(bob.clone());
    chatroom.borrow_mut().register_user(charlie.clone());

    println!(
        "\n  チャットルーム「{}」に{}人が参加",
        chatroom.borrow().name(),
        chatroom.borrow().user_count()
    );

    println!("\n  メッセージ送信:");
    alice.borrow().send("プロジェクトを開始します".to_string());
    chatroom
        .borrow()
        .broadcast("Alice".to_string(), "プロジェクトを開始します".to_string());

    bob.borrow().send("了解しました".to_string());
    chatroom
        .borrow()
        .broadcast("Bob".to_string(), "了解しました".to_string());

    println!("\n2. 航空管制システム:");
    let control_tower = Rc::new(RefCell::new(ControlTower::new()));

    let flight1 = Aircraft::new("JAL123".to_string(), control_tower.clone());
    let flight2 = Aircraft::new("ANA456".to_string(), control_tower.clone());
    let flight3 = Aircraft::new("SKY789".to_string(), control_tower.clone());

    control_tower
        .borrow_mut()
        .register_aircraft(flight1.clone());
    control_tower
        .borrow_mut()
        .register_aircraft(flight2.clone());
    control_tower
        .borrow_mut()
        .register_aircraft(flight3.clone());

    println!(
        "\n  管制塔に{}機が登録されました",
        control_tower.borrow().aircraft_count()
    );

    println!("\n  着陸リクエスト:");
    flight1.borrow().request_landing();
    control_tower.borrow().request_landing("JAL123".to_string());

    println!("\n✓ Mediatorパターンにより、オブジェクト間の複雑な相互作用を整理できました");
}

/// Mementoパターンのデモ
pub fn demo_memento() {
    use memento::{GameState, History, TextEditor};

    println!("=== Mementoパターンのデモ ===\n");

    println!("1. テキストエディタのUndo/Redo:");
    let mut editor = TextEditor::new();
    let mut history = History::new();

    println!("\n  初期状態を保存");
    editor.set_text("".to_string());
    history.save(editor.save());

    println!("  「こんにちは」と入力");
    editor.set_text("こんにちは".to_string());
    history.save(editor.save());

    println!("  「世界」を追加");
    editor.set_text("こんにちは世界".to_string());
    history.save(editor.save());

    println!("  現在のテキスト: {}", editor.text());

    println!("\n  Undo実行:");
    if let Some(memento) = history.undo() {
        editor.restore(memento);
        println!("  → {}", editor.text());
    }

    println!("\n  さらにUndo実行:");
    if let Some(memento) = history.undo() {
        editor.restore(memento);
        println!("  → {}", editor.text());
    }

    println!("\n2. ゲームのセーブ機能:");
    let mut game = GameState::new();

    println!("\n  レベル1でセーブ");
    game.set_level(1);
    game.set_score(100);
    let checkpoint1 = game.save();

    println!("  レベル3まで進む（スコア: 500）");
    game.set_level(3);
    game.set_score(500);
    println!("  現在: レベル{}, スコア{}", game.level(), game.score());

    println!("\n  セーブポイントをロード");
    game.restore(checkpoint1);
    println!("  → レベル{}, スコア{}", game.level(), game.score());

    println!("\n✓ Mementoパターンにより、状態の保存と復元を実現できました");
}

/// Observerパターンのデモ
pub fn demo_observer() {
    use observer::{EmailSubscriber, NewsAgency, SmsSubscriber};

    println!("=== Observerパターンのデモ ===\n");

    println!("1. ニュース配信システムの作成:");
    let mut agency = NewsAgency::new();

    println!("  購読者を登録...");
    agency.attach(Box::new(EmailSubscriber::new("alice@example.com")));
    agency.attach(Box::new(EmailSubscriber::new("bob@example.com")));
    agency.attach(Box::new(SmsSubscriber::new("090-1234-5678")));

    println!("  現在の購読者数: {}\n", agency.subscriber_count());

    // ニュースを配信
    println!("2. ニュースを配信:");
    agency.publish_news("Rustの新バージョンがリリースされました！");

    println!("\n3. 別のニュースを配信:");
    agency.publish_news("デザインパターン学習が完了しました");

    println!("\n✓ Observerパターンにより、1つの変更が複数のオブザーバーに自動通知されました");
}

/// Stateパターンのデモ
pub fn demo_state() {
    use state::{Document, TrafficLight};

    println!("=== Stateパターンのデモ ===\n");

    println!("1. ドキュメントのワークフロー:");
    let mut document = Document::new();

    println!("\n  現在の状態: {}", document.get_state_name());
    println!("  {}", document.render());

    println!("\n  審査に提出:");
    document.moderate();
    println!("  現在の状態: {}", document.get_state_name());
    println!("  {}", document.render());

    println!("\n  公開:");
    document.publish();
    println!("  現在の状態: {}", document.get_state_name());
    println!("  {}", document.render());

    println!("\n2. 信号機の状態遷移:");
    let mut light = TrafficLight::new();

    println!("\n  現在: {}", light.current_state());

    light.change();
    println!("  次: {}", light.current_state());

    light.change();
    println!("  次: {}", light.current_state());

    light.change();
    println!("  次: {}", light.current_state());

    println!("\n✓ Stateパターンにより、状態ごとの振る舞いをカプセル化できました");
}

/// Strategyパターンのデモ
pub fn demo_strategy() {
    use strategy::{AggressiveAttack, BalancedAttack, DefensiveAttack, Enemy};

    println!("=== Strategyパターンのデモ ===\n");

    // 異なる戦略を持つ敵を作成
    println!("1. 異なる戦略を持つ敵キャラクターを生成:");

    let aggressive_enemy = Enemy::new("オーク", Box::new(AggressiveAttack));
    println!("\n  {}", aggressive_enemy.perform_attack());

    let defensive_enemy = Enemy::new("トータス", Box::new(DefensiveAttack));
    println!("  {}", defensive_enemy.perform_attack());

    let balanced_enemy = Enemy::new("ナイト", Box::new(BalancedAttack));
    println!("  {}", balanced_enemy.perform_attack());

    // 戦略の動的な切り替え
    println!("\n2. 戦略の動的な切り替え:");
    let mut dragon = Enemy::new("ドラゴン", Box::new(AggressiveAttack));
    println!("\n  最初の戦略:");
    println!("  {}", dragon.perform_attack());

    println!("\n  体力が減ったので防御的に変更:");
    dragon.set_strategy(Box::new(DefensiveAttack));
    println!("  {}", dragon.perform_attack());

    println!("\n✓ Strategyパターンにより、実行時にアルゴリズムを切り替えられました");
}

/// Template Methodパターンのデモ
pub fn demo_template_method() {
    use template_method::{Beverage, Coffee, Document, HtmlDocument, MarkdownDocument, Tea};

    println!("=== Template Methodパターンのデモ ===\n");

    println!("1. 飲料の準備プロセス:");

    println!("\n  【お茶の準備】");
    let tea = Tea;
    let tea_process = tea.prepare_beverage();
    for line in tea_process.lines() {
        println!("  {}", line);
    }

    println!("\n  【コーヒーの準備】");
    let coffee = Coffee;
    let coffee_process = coffee.prepare_beverage();
    for line in coffee_process.lines() {
        println!("  {}", line);
    }

    println!("\n2. ドキュメント生成:");

    println!("\n  【HTMLドキュメント】");
    let html_doc = HtmlDocument::new("ウェブページ".to_string());
    let html_output = html_doc.generate();
    println!("{}", html_output);

    println!("\n  【Markdownドキュメント】");
    let md_doc = MarkdownDocument::new("技術文書".to_string());
    let md_output = md_doc.generate();
    println!("{}", md_output);

    println!("\n✓ Template Methodパターンにより、アルゴリズムの骨組みを統一できました");
}

/// Visitorパターンのデモ
pub fn demo_visitor() {
    use visitor::{
        AreaCalculator, Circle, Directory, File, FileSizeCalculator, FileSystemElement,
        PerimeterCalculator, Rectangle, Shape, Triangle,
    };

    println!("=== Visitorパターンのデモ ===\n");

    println!("1. 図形の面積計算:");
    let shapes: Vec<Box<dyn Shape>> = vec![
        Box::new(Circle::new(5.0)),
        Box::new(Rectangle::new(4.0, 6.0)),
        Box::new(Triangle::new(3.0, 4.0)),
    ];

    let mut area_calc = AreaCalculator::new();

    println!("\n  各図形の面積を計算:");
    for shape in &shapes {
        shape.accept(&mut area_calc);
    }

    println!("  合計面積: {:.2}", area_calc.total_area());

    println!("\n2. 図形の周囲の長さ計算:");
    let mut perimeter_calc = PerimeterCalculator::new();

    for shape in &shapes {
        shape.accept(&mut perimeter_calc);
    }

    println!("  合計周囲長: {:.2}", perimeter_calc.total_perimeter());

    println!("\n3. ファイルシステムのサイズ計算:");
    let mut project_dir = Directory::new("project".to_string());

    project_dir.add(Box::new(File::new("main.rs".to_string(), 1024)));
    project_dir.add(Box::new(File::new("lib.rs".to_string(), 512)));
    project_dir.add(Box::new(File::new("README.md".to_string(), 256)));

    let mut size_calc = FileSizeCalculator::new();
    project_dir.accept(&mut size_calc);

    println!(
        "\n  プロジェクトの合計サイズ: {} bytes",
        size_calc.total_size()
    );

    println!("\n✓ Visitorパターンにより、データ構造と処理を分離できました");
}
