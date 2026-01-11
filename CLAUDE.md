# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## プロジェクト概要

このプロジェクトは、Gang of Four (GoF) の23のデザインパターンをRustで実装した教育用リポジトリです。各パターンは3つのカテゴリに分類されています:

- **生成パターン** (`src/creational/`): オブジェクト生成に関するパターン
- **構造パターン** (`src/structural/`): クラス・オブジェクトの構造に関するパターン
- **振る舞いパターン** (`src/behavioral/`): オブジェクト間の責任分担や相互作用に関するパターン

各パターンの実装には、SOLID原則との関係性を意識した設計が含まれています。詳細は `docs/solid_and_gof_patterns.md` を参照してください。

## 開発コマンド

### ビルドと実行

```bash
# プロジェクトをビルド
cargo build

# リリースビルド
cargo build --release

# 実装済みのパターンデモを実行
cargo run
```

### テスト

```bash
# すべてのテストを実行
cargo test

# 特定のパターンのテストのみ実行（例: factory）
cargo test factory

# テストの詳細出力
cargo test -- --nocapture

# テストをコンパイルのみ（実行しない）
cargo test --no-run
```

### コード品質

```bash
# コードフォーマット
cargo fmt

# フォーマットチェック（CIで使用）
cargo fmt --check

# Lintチェック
cargo clippy

# Lintの自動修正
cargo clippy --fix
```

## アーキテクチャ

### モジュール構造

プロジェクトは以下の階層構造を持ちます:

```
src/
├── lib.rs              # クレートルート（3つのカテゴリモジュールを公開）
├── main.rs             # エントリポイント（デモ実行）
├── creational.rs       # 生成パターンのデモ関数を集約
├── behavioral.rs       # 振る舞いパターンのデモ関数を集約
├── structural.rs       # 構造パターンのデモ関数を集約
├── creational/         # 生成パターンの実装
│   ├── factory.rs
│   ├── abstract_factory.rs
│   ├── builder.rs
│   ├── prototype.rs
│   └── singleton.rs
├── behavioral/         # 振る舞いパターンの実装（大半が未実装）
│   ├── strategy.rs
│   ├── observer.rs
│   └── ...
└── structural/         # 構造パターンの実装（大半が未実装）
    ├── adapter.rs
    ├── decorator.rs
    └── ...
```

### パターン実装の構造

各パターンファイルは以下の構造に従います:

1. **トレイト/インターフェース定義**: 抽象化レイヤー（例: `Character`, `CharacterFactory`）
2. **具体的な実装**: トレイトを実装する構造体（例: `Warrior`, `Mage`, `WarriorFactory`）
3. **テストモジュール**: `#[cfg(test)]` 配下に単体テストを配置

### デモ関数の役割

各カテゴリモジュール（`creational.rs`, `behavioral.rs`, `structural.rs`）には:

- `run_all_demos()`: すべてのパターンのデモを順次実行
- `demo_<pattern_name>()`: 個別パターンのデモ関数（日本語での説明付き）

これらのデモ関数は教育目的であり、各パターンの使用例を視覚的に示します。

### Rustにおけるトレイトオブジェクトとポインタ

このプロジェクトでは、以下の使い分けがされています:

- **`Box<dyn Trait>`**: 動的ディスパッチが必要な場合（異なる型を同じコレクションに格納）
- **具体的な型の返却**: パフォーマンスが重要、または型が静的に決定できる場合

例: `CharacterFactory::create_character()` は `Box<dyn Character>` を返し、実行時に異なるキャラクター型を生成可能にしています。

## 新しいパターンの追加方法

1. 対応するディレクトリに新しいファイルを作成（例: `src/behavioral/new_pattern.rs`）
2. カテゴリモジュール（例: `src/behavioral.rs`）に `pub mod new_pattern;` を追加
3. デモ関数 `demo_new_pattern()` を実装し、`run_all_demos()` から呼び出す
4. `#[cfg(test)]` モジュールにテストを追加

## ドキュメント

- `docs/solid_and_gof_patterns.md`: 各パターンとSOLID原則の関係性を詳述した日本語ドキュメント
  - パターンごとに関連するSOLID原則を説明
  - パターンとSOLID原則のマトリックス表
  - 実践的なガイドライン
