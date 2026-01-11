//! 構造パターン（Structural Patterns）
//!
//! このモジュールには、クラスやオブジェクトの構造に関するデザインパターンが含まれています。
//!
//! ## 含まれるパターン
//!
//! - **Adapter**: 既存のインターフェースを別のインターフェースに変換
//! - **Bridge**: 抽象と実装を分離し、それぞれを独立に変更可能にする
//! - **Composite**: オブジェクトをツリー構造で表現し、統一的に扱う
//! - **Decorator**: オブジェクトに動的に新しい機能を追加
//! - **Facade**: 複雑なサブシステムへのシンプルなインターフェースを提供
//! - **Flyweight**: 多数の細かいオブジェクトを効率的に共有
//! - **Proxy**: 別のオブジェクトへのアクセスを制御する代理オブジェクト

pub mod adapter;
pub mod bridge;
pub mod composite;
pub mod decorator;
pub mod facade;
pub mod flyweight;
pub mod proxy;

/// すべての構造パターンのデモを実行
pub fn run_all_demos() {
    demo_adapter();
    demo_bridge();
    demo_composite();
    demo_decorator();
    demo_facade();
    demo_flyweight();
    demo_proxy();
}

/// Adapterパターンのデモ
pub fn demo_adapter() {
    use adapter::*;

    println!("=== Adapterパターンのデモ ===\n");
    println!("Adapterパターンは、既存のインターフェースを別のインターフェースに変換します。");
    println!("この例では、AudioPlayerがMP3を直接再生し、VLCとMP4はアダプター経由で再生します。\n");

    let player = AudioPlayer::new();

    // MP3は直接再生
    println!("1. MP3ファイルの再生（直接再生）:");
    if let Err(e) = player.play("mp3", "beyond_the_horizon.mp3") {
        println!("エラー: {}", e);
    }
    println!();

    // VLCはアダプター経由
    println!("2. VLCファイルの再生（アダプター経由）:");
    if let Err(e) = player.play("vlc", "far_far_away.vlc") {
        println!("エラー: {}", e);
    }
    println!();

    // MP4はアダプター経由
    println!("3. MP4ファイルの再生（アダプター経由）:");
    if let Err(e) = player.play("mp4", "mind_me.mp4") {
        println!("エラー: {}", e);
    }
    println!();

    // サポートされていない形式
    println!("4. サポートされていない形式の再生試行:");
    if let Err(e) = player.play("avi", "movie.avi") {
        println!("エラー: {}", e);
    }
    println!();

    println!("Adapterパターンにより、既存のAdvancedMediaPlayerを変更せずに");
    println!("MediaPlayerインターフェースで使用できるようになりました。\n");
}

/// Bridgeパターンのデモ
pub fn demo_bridge() {
    use bridge::*;

    println!("=== Bridgeパターンのデモ ===\n");
    println!("Bridgeパターンは、抽象と実装を分離し、それぞれを独立に変更できるようにします。");
    println!("この例では、図形（抽象）と描画API（実装）を独立に扱えます。\n");

    // SVG APIで円を描画
    println!("1. SVG APIで円を描画:");
    let svg_api = SvgDrawingApi::new();
    let circle = Circle::new(10.0, 20.0, 5.0, svg_api);
    println!("  {}", circle.draw());
    println!();

    // Canvas APIで円を描画
    println!("2. Canvas APIで円を描画:");
    let canvas_api = CanvasDrawingApi::new();
    let circle = Circle::new(15.0, 25.0, 7.0, canvas_api);
    println!("  {}", circle.draw());
    println!();

    // SVG APIで長方形を描画
    println!("3. SVG APIで長方形を描画:");
    let svg_api = SvgDrawingApi::new();
    let rect = Rectangle::new(5.0, 10.0, 20.0, 15.0, svg_api);
    println!("  {}", rect.draw());
    println!();

    // Canvas APIで長方形を描画
    println!("4. Canvas APIで長方形を描画:");
    let canvas_api = CanvasDrawingApi::new();
    let rect = Rectangle::new(8.0, 12.0, 25.0, 18.0, canvas_api);
    println!("  {}", rect.draw());
    println!();

    println!("Bridgeパターンにより、図形と描画APIを独立に拡張できます。\n");
}

/// Compositeパターンのデモ
pub fn demo_composite() {
    use composite::*;

    println!("=== Compositeパターンのデモ ===\n");
    println!("Compositeパターンは、オブジェクトをツリー構造で表現し、");
    println!("個別と複合を統一的に扱えるようにします。\n");

    // プロジェクトディレクトリ構造を作成
    let mut root = Directory::new("design-patterns");

    // srcディレクトリ
    let mut src = Directory::new("src");
    src.add(Box::new(File::new("main.rs", 500)));
    src.add(Box::new(File::new("lib.rs", 1200)));

    let mut structural = Directory::new("structural");
    structural.add(Box::new(File::new("bridge.rs", 3500)));
    structural.add(Box::new(File::new("composite.rs", 2800)));
    structural.add(Box::new(File::new("decorator.rs", 2200)));

    src.add(Box::new(structural));

    // docsディレクトリ
    let mut docs = Directory::new("docs");
    docs.add(Box::new(File::new("README.md", 800)));
    docs.add(Box::new(File::new("patterns.md", 5000)));

    root.add(Box::new(src));
    root.add(Box::new(docs));
    root.add(Box::new(File::new("Cargo.toml", 300)));

    println!("プロジェクト構造:");
    println!("{}", root.display(0));

    println!("合計サイズ: {} bytes", root.get_size());
    println!("\nCompositeパターンにより、ファイルとディレクトリを統一的に扱えます。\n");
}

/// Decoratorパターンのデモ
pub fn demo_decorator() {
    use decorator::*;

    println!("=== Decoratorパターンのデモ ===\n");
    println!("Decoratorパターンは、オブジェクトに動的に新しい機能を追加します。\n");

    // シンプルなコーヒー
    println!("1. シンプルなコーヒー:");
    let coffee = SimpleCoffee::new();
    println!("  {}: {}円", coffee.description(), coffee.cost());
    println!();

    // ミルク入りコーヒー
    println!("2. ミルク入りコーヒー:");
    let coffee = SimpleCoffee::new();
    let coffee = MilkDecorator::new(Box::new(coffee));
    println!("  {}: {}円", coffee.description(), coffee.cost());
    println!();

    // カスタマイズコーヒー（ミルク + 砂糖）
    println!("3. カスタマイズコーヒー（ミルク + 砂糖）:");
    let coffee = SimpleCoffee::new();
    let coffee = MilkDecorator::new(Box::new(coffee));
    let coffee = SugarDecorator::new(Box::new(coffee));
    println!("  {}: {}円", coffee.description(), coffee.cost());
    println!();

    // 豪華なコーヒー（全部入り）
    println!("4. 豪華なコーヒー（全部入り）:");
    let coffee = SimpleCoffee::new();
    let coffee = MilkDecorator::new(Box::new(coffee));
    let coffee = SugarDecorator::new(Box::new(coffee));
    let coffee = WhipDecorator::new(Box::new(coffee));
    println!("  {}: {}円", coffee.description(), coffee.cost());
    println!();

    println!("Decoratorパターンにより、実行時に柔軟に機能を追加できます。\n");
}

/// Facadeパターンのデモ
pub fn demo_facade() {
    use facade::*;

    println!("=== Facadeパターンのデモ ===\n");
    println!("Facadeパターンは、複雑なサブシステムへのシンプルなインターフェースを提供します。\n");

    let theater = HomeTheaterFacade::new();

    println!("映画を観る準備:");
    let log = theater.watch_movie("Inception");
    for line in log.lines() {
        println!("  {}", line);
    }
    println!();

    println!("映画鑑賞中...\n");

    println!("映画終了:");
    let log = theater.end_movie();
    for line in log.lines() {
        println!("  {}", line);
    }
    println!();

    println!("Facadeパターンにより、複雑な操作を1つのメソッド呼び出しで実行できます。\n");
}

/// Flyweightパターンのデモ
pub fn demo_flyweight() {
    use flyweight::*;
    use std::rc::Rc;

    println!("=== Flyweightパターンのデモ ===\n");
    println!("Flyweightパターンは、多数の細かいオブジェクトを効率的に共有します。\n");

    let mut factory = CharacterStyleFactory::new();

    // スタイルを作成
    let arial12 = factory.get_style("Arial", 12, "black");
    let times14 = factory.get_style("Times New Roman", 14, "red");

    // 文字列を作成（スタイルは共有）
    println!("「Hello World」を2つのスタイルで表示:");
    let text = vec![
        Character::new('H', 0, 0, Rc::clone(&arial12)),
        Character::new('e', 10, 0, Rc::clone(&arial12)),
        Character::new('l', 20, 0, Rc::clone(&arial12)),
        Character::new('l', 30, 0, Rc::clone(&arial12)),
        Character::new('o', 40, 0, Rc::clone(&arial12)),
        Character::new(' ', 50, 0, Rc::clone(&arial12)),
        Character::new('W', 60, 0, Rc::clone(&times14)),
        Character::new('o', 70, 0, Rc::clone(&times14)),
        Character::new('r', 80, 0, Rc::clone(&times14)),
        Character::new('l', 90, 0, Rc::clone(&times14)),
        Character::new('d', 100, 0, Rc::clone(&times14)),
    ];

    for ch in &text {
        println!("  {}", ch.display());
    }
    println!();

    println!("文字数: {}", text.len());
    println!("共有されているスタイル数: {}", factory.get_cache_size());
    println!("\n1000文字作成してもスタイルは3つのみ:");

    // 大量の文字を作成
    let style1 = factory.get_style("Courier", 10, "blue");
    let mut large_text = Vec::new();
    for i in 0..1000 {
        let style = match i % 3 {
            0 => Rc::clone(&arial12),
            1 => Rc::clone(&times14),
            _ => Rc::clone(&style1),
        };
        large_text.push(Character::new('X', i * 10, 0, style));
    }

    println!("  文字数: {}", large_text.len());
    println!("  スタイル数: {}", factory.get_cache_size());
    println!("\nFlyweightパターンにより、メモリ使用量を大幅に削減できます。\n");
}

/// Proxyパターンのデモ
pub fn demo_proxy() {
    use proxy::*;

    println!("=== Proxyパターンのデモ ===\n");
    println!("Proxyパターンは、別のオブジェクトへのアクセスを制御する代理を提供します。\n");

    // 遅延読み込みプロキシ
    println!("1. 遅延読み込みプロキシ:");
    let mut proxy = ProxyImage::new("vacation_photo.jpg");

    println!("  初回表示（画像を読み込む）:");
    let result = proxy.display();
    for line in result.lines() {
        println!("    {}", line);
    }
    println!();

    println!("  2回目の表示（キャッシュから取得）:");
    let result = proxy.display();
    for line in result.lines() {
        println!("    {}", line);
    }
    println!("  読み込み回数: {}\n", proxy.get_load_count());

    // アクセス制御プロキシ
    println!("2. アクセス制御プロキシ:");
    let image1 = RealImage::new("public_document.jpg");
    let mut proxy1 = AccessControlProxy::new(image1, true);
    println!("  権限あり:");
    let result = proxy1.display();
    for line in result.lines() {
        println!("    {}", line);
    }
    println!();

    let image2 = RealImage::new("confidential.jpg");
    let mut proxy2 = AccessControlProxy::new(image2, false);
    println!("  権限なし:");
    let result = proxy2.display();
    for line in result.lines() {
        println!("    {}", line);
    }
    println!();

    // ログ記録プロキシ
    println!("3. ログ記録プロキシ:");
    let image = RealImage::new("report.jpg");
    let mut logging_proxy = LoggingProxy::new(image);
    let result = logging_proxy.display();
    for line in result.lines() {
        println!("  {}", line);
    }
    println!("  アクセス回数: {}\n", logging_proxy.get_access_count());

    println!("Proxyパターンにより、アクセス制御、遅延読み込み、ログ記録などを実現できます。\n");
}
