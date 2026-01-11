//! Bridgeパターン
//!
//! 抽象と実装を分離し、それぞれを独立に変更できるようにするパターン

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
