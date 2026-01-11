//! Bridgeパターン
//!
//! 抽象と実装を分離し、それぞれを独立に変更できるようにするパターン

/// 描画APIのトレイト（実装側の抽象化）
pub trait DrawingApi {
    fn draw_circle(&self, x: f64, y: f64, radius: f64) -> String;
    fn draw_rectangle(&self, x: f64, y: f64, width: f64, height: f64) -> String;
}

/// SVG描画API（具体的な実装1）
pub struct SvgDrawingApi;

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
        format!("SVG: Rectangle at ({}, {}) with size {}x{}", x, y, width, height)
    }
}

/// Canvas描画API（具体的な実装2）
pub struct CanvasDrawingApi;

impl CanvasDrawingApi {
    pub fn new() -> Self {
        CanvasDrawingApi
    }
}

impl DrawingApi for CanvasDrawingApi {
    fn draw_circle(&self, x: f64, y: f64, radius: f64) -> String {
        format!("Canvas: Drawing circle at ({}, {}) with radius {}", x, y, radius)
    }

    fn draw_rectangle(&self, x: f64, y: f64, width: f64, height: f64) -> String {
        format!("Canvas: Drawing rectangle at ({}, {}) with size {}x{}", x, y, width, height)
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
        self.drawing_api.draw_rectangle(self.x, self.y, self.width, self.height)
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
