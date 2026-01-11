//! Bridgeパターン
//!
//! 抽象と実装を分離し、それぞれを独立に変更できるようにするパターン
//!
//! ## Bridgeパターンの価値
//!
//! ### 1. 継承の爆発的増加を防ぐ
//! - **問題**: 2つの独立した軸（図形と描画API）がある場合、継承だけで実装すると組み合わせが爆発
//! - **例**: 図形3種類（円、四角、三角）× 描画API 2種類（SVG、Canvas）= 6個のクラスが必要
//! - **解決**: Bridgeパターンなら、図形3個 + 描画API 2個 = 合計5個で済む
//!
//! ### 2. 抽象と実装を独立に変更できる
//! - **抽象側（図形）の変更**: 新しい図形を追加しても、描画APIには影響しない
//! - **実装側（描画API）の変更**: 新しい描画方式を追加しても、図形クラスには影響しない
//! - **例**: WebGL描画を追加する場合、`WebGlDrawingApi`を実装するだけで全図形が利用可能
//!
//! ### 3. 実行時に実装を切り替えられる
//! - コンパイル時ではなく、実行時に使用する実装を選択できる
//! - 同じ図形でも、状況に応じて異なる描画方式を使える
//! - 例: ユーザー設定に応じてSVGとCanvasを切り替える
//!
//! ### 4. 実世界での具体例
//!
//! #### ケース1: UIコンポーネント × プラットフォーム
//! ```text
//! 抽象: Button, TextField, Window（UIコンポーネント）
//! 実装: WindowsAPI, MacAPI, LinuxAPI（プラットフォーム）
//!
//! → Bridgeパターンで分離すれば、新しいコンポーネントや
//!    新しいプラットフォームを独立に追加できる
//! ```
//!
//! #### ケース2: データベースドライバー
//! ```text
//! 抽象: Query, Transaction, Connection（データベース操作）
//! 実装: MySQLDriver, PostgresDriver, SQLiteDriver
//!
//! → アプリケーションコードはデータベース固有の実装を意識せず、
//!    設定ファイルでドライバーを切り替えられる
//! ```
//!
//! #### ケース3: デバイスドライバー
//! ```text
//! 抽象: RemoteControl（リモコンの操作）
//! 実装: TV, Radio, AirConditioner（制御対象デバイス）
//!
//! → 同じリモコンで異なるデバイスを制御できる
//! ```
//!
//! ### まとめ: Bridgeパターンがないと困ること
//! - 継承階層が複雑になり、クラス数が爆発的に増える
//! - 一方を変更すると他方も影響を受ける（密結合）
//! - 新しい組み合わせを追加するたびに新しいクラスが必要
//! - テストが困難（すべての組み合わせをテストする必要がある）
//!
//! ### まとめ: Bridgeパターンがあると嬉しいこと
//! - クラス数を大幅に削減できる（n + m vs n × m）
//! - 抽象と実装を独立に変更・拡張できる（疎結合）
//! - コードの再利用性が向上する
//! - テストしやすい（抽象側と実装側を独立にテスト可能）
//! - 実行時の柔軟性が高まる
//!
//! ## SOLID原則との関係
//! - **単一責任原則 (SRP)**: 抽象（図形の形状）と実装（描画方法）を分離
//! - **開放閉鎖原則 (OCP)**: 新しい図形や描画APIを既存コードを変更せずに追加可能
//! - **リスコフの置換原則 (LSP)**: 各実装は`DrawingApi`トレイトを正しく実装
//! - **インターフェース分離原則 (ISP)**: 抽象側と実装側のインターフェースを分離
//! - **依存性逆転原則 (DIP)**: 図形は具象描画APIではなく`DrawingApi`トレイトに依存

/// 描画APIのトレイト（実装側の抽象化）
pub trait DrawingApi {
    fn draw_circle(&self, x: f64, y: f64, radius: f64) -> String;
    fn draw_rectangle(&self, x: f64, y: f64, width: f64, height: f64) -> String;
}

/// SVG描画API（具体的な実装1）
pub struct SvgDrawingApi;

impl Default for SvgDrawingApi {
    fn default() -> Self {
        Self::new()
    }
}

impl SvgDrawingApi {
    pub fn new() -> Self {
        SvgDrawingApi
    }
}

impl DrawingApi for SvgDrawingApi {
    fn draw_circle(&self, x: f64, y: f64, radius: f64) -> String {
        format!("SVG: Circle at ({}, {}) with radius {}", x, y, radius)
    }

    fn draw_rectangle(&self, x: f64, y: f64, width: f64, height: f64) -> String {
        format!(
            "SVG: Rectangle at ({}, {}) with size {}x{}",
            x, y, width, height
        )
    }
}

/// Canvas描画API（具体的な実装2）
pub struct CanvasDrawingApi;

impl Default for CanvasDrawingApi {
    fn default() -> Self {
        Self::new()
    }
}

impl CanvasDrawingApi {
    pub fn new() -> Self {
        CanvasDrawingApi
    }
}

impl DrawingApi for CanvasDrawingApi {
    fn draw_circle(&self, x: f64, y: f64, radius: f64) -> String {
        format!(
            "Canvas: Drawing circle at ({}, {}) with radius {}",
            x, y, radius
        )
    }

    fn draw_rectangle(&self, x: f64, y: f64, width: f64, height: f64) -> String {
        format!(
            "Canvas: Drawing rectangle at ({}, {}) with size {}x{}",
            x, y, width, height
        )
    }
}

/// 図形の抽象（抽象側の抽象化）
pub trait Shape {
    fn draw(&self) -> String;
}

/// 円（抽象側の具体実装1）
pub struct Circle<T: DrawingApi> {
    x: f64,
    y: f64,
    radius: f64,
    drawing_api: T,
}

impl<T: DrawingApi> Circle<T> {
    pub fn new(x: f64, y: f64, radius: f64, drawing_api: T) -> Self {
        Circle {
            x,
            y,
            radius,
            drawing_api,
        }
    }
}

impl<T: DrawingApi> Shape for Circle<T> {
    fn draw(&self) -> String {
        self.drawing_api.draw_circle(self.x, self.y, self.radius)
    }
}

/// 長方形（抽象側の具体実装2）
pub struct Rectangle<T: DrawingApi> {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    drawing_api: T,
}

impl<T: DrawingApi> Rectangle<T> {
    pub fn new(x: f64, y: f64, width: f64, height: f64, drawing_api: T) -> Self {
        Rectangle {
            x,
            y,
            width,
            height,
            drawing_api,
        }
    }
}

impl<T: DrawingApi> Shape for Rectangle<T> {
    fn draw(&self) -> String {
        self.drawing_api
            .draw_rectangle(self.x, self.y, self.width, self.height)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_circle_with_svg_api() {
        let svg_api = SvgDrawingApi::new();
        let circle = Circle::new(5.0, 10.0, 3.0, svg_api);
        let result = circle.draw();
        assert!(result.contains("SVG"));
        assert!(result.contains("Circle"));
        assert!(result.contains("(5, 10)"));
        assert!(result.contains("radius 3"));
    }

    #[test]
    fn test_circle_with_canvas_api() {
        let canvas_api = CanvasDrawingApi::new();
        let circle = Circle::new(5.0, 10.0, 3.0, canvas_api);
        let result = circle.draw();
        assert!(result.contains("Canvas"));
        assert!(result.contains("circle"));
        assert!(result.contains("5"));
        assert!(result.contains("10"));
        assert!(result.contains("3"));
    }

    #[test]
    fn test_rectangle_with_svg_api() {
        let svg_api = SvgDrawingApi::new();
        let rectangle = Rectangle::new(1.0, 2.0, 10.0, 5.0, svg_api);
        let result = rectangle.draw();
        assert!(result.contains("SVG"));
        assert!(result.contains("Rectangle"));
        assert!(result.contains("(1, 2)"));
        assert!(result.contains("10x5"));
    }

    #[test]
    fn test_rectangle_with_canvas_api() {
        let canvas_api = CanvasDrawingApi::new();
        let rectangle = Rectangle::new(1.0, 2.0, 10.0, 5.0, canvas_api);
        let result = rectangle.draw();
        assert!(result.contains("Canvas"));
        assert!(result.contains("rectangle"));
        assert!(result.contains("1"));
        assert!(result.contains("2"));
        assert!(result.contains("10"));
        assert!(result.contains("5"));
    }

    #[test]
    fn test_shape_independence() {
        // 同じ実装で異なる図形を作成できることを確認
        let api = SvgDrawingApi::new();
        let circle = Circle::new(0.0, 0.0, 1.0, api);
        let result1 = circle.draw();

        let api2 = SvgDrawingApi::new();
        let rect = Rectangle::new(0.0, 0.0, 2.0, 2.0, api2);
        let result2 = rect.draw();

        assert_ne!(result1, result2);
        assert!(result1.contains("Circle"));
        assert!(result2.contains("Rectangle"));
    }
}
