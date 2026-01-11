//! Visitorパターン
//!
//! データ構造と処理を分離するパターン
//!
//! ## Visitorパターンの価値
//!
//! ### 1. 新しい操作を追加しやすい
//! - データ構造を変更せず、新しい処理を追加できる
//! - 操作ごとにVisitorクラスを作成
//!
//! ### 2. 関連する操作を1箇所にまとめる
//! - 処理がVisitorクラスに集約
//! - データ構造の各要素に処理が散らばらない
//!
//! ### 3. Double Dispatch（二重ディスパッチ）
//! - 実行時に適切なメソッドを選択
//! - 型安全な処理の分岐
//!
//! ### 4. 実世界での具体例
//!
//! #### ケース1: ファイルシステム
//! ```
//! 問題: ファイルとディレクトリに対して、サイズ計算、検索、圧縮など複数の操作を行いたい
//!
//! Visitor を使用:
//!   - SizeCalculatorVisitor: サイズを計算
//!   - SearchVisitor: 特定のファイルを検索
//!   - CompressVisitor: 圧縮処理
//!
//! → File/Directoryクラスを変更せず、新しい操作を追加可能
//! ```
//!
//! ## SOLID原則との関係
//! - **開放閉鎖原則 (OCP)**: 新しい操作を追加してもデータ構造は変更不要
//! - **単一責任原則 (SRP)**: 各Visitorは1つの操作のみを担当

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_area_calculator() {
        // 図形の面積を計算
        let shapes: Vec<Box<dyn Shape>> = vec![
            Box::new(Circle::new(5.0)),
            Box::new(Rectangle::new(4.0, 6.0)),
            Box::new(Triangle::new(3.0, 4.0)),
        ];
        
        let mut calculator = AreaCalculator::new();
        
        for shape in &shapes {
            shape.accept(&mut calculator);
        }
        
        let total_area = calculator.total_area();
        assert!(total_area > 0.0);
    }

    #[test]
    fn test_perimeter_calculator() {
        // 図形の周囲の長さを計算
        let circle = Circle::new(5.0);
        let rectangle = Rectangle::new(4.0, 6.0);
        
        let mut perimeter_calc = PerimeterCalculator::new();
        
        circle.accept(&mut perimeter_calc);
        rectangle.accept(&mut perimeter_calc);
        
        let total_perimeter = perimeter_calc.total_perimeter();
        assert!(total_perimeter > 0.0);
    }

    #[test]
    fn test_circle_area() {
        // 円の面積計算
        let circle = Circle::new(10.0);
        let mut calculator = AreaCalculator::new();
        
        circle.accept(&mut calculator);
        
        let area = calculator.total_area();
        // π * 10^2 ≈ 314.159
        assert!((area - 314.159).abs() < 1.0);
    }

    #[test]
    fn test_rectangle_area() {
        // 長方形の面積計算
        let rectangle = Rectangle::new(5.0, 10.0);
        let mut calculator = AreaCalculator::new();
        
        rectangle.accept(&mut calculator);
        
        let area = calculator.total_area();
        assert_eq!(area, 50.0);
    }

    #[test]
    fn test_file_size_visitor() {
        // ファイルサイズの計算
        let file1 = File::new("document.txt".to_string(), 1024);
        let file2 = File::new("image.jpg".to_string(), 2048);
        
        let mut size_calc = FileSizeCalculator::new();
        
        file1.accept(&mut size_calc);
        file2.accept(&mut size_calc);
        
        assert_eq!(size_calc.total_size(), 3072);
    }

    #[test]
    fn test_directory_visitor() {
        // ディレクトリの訪問
        let mut dir = Directory::new("project".to_string());
        dir.add(Box::new(File::new("main.rs".to_string(), 512)));
        dir.add(Box::new(File::new("lib.rs".to_string(), 256)));
        
        let mut size_calc = FileSizeCalculator::new();
        dir.accept(&mut size_calc);
        
        assert_eq!(size_calc.total_size(), 768);
    }

    #[test]
    fn test_multiple_visitors_on_same_structure() {
        // 同じ構造に対して複数のVisitorを適用
        let shapes: Vec<Box<dyn Shape>> = vec![
            Box::new(Circle::new(3.0)),
            Box::new(Rectangle::new(2.0, 3.0)),
        ];
        
        // 面積計算
        let mut area_calc = AreaCalculator::new();
        for shape in &shapes {
            shape.accept(&mut area_calc);
        }
        
        // 周囲の長さ計算
        let mut perimeter_calc = PerimeterCalculator::new();
        for shape in &shapes {
            shape.accept(&mut perimeter_calc);
        }
        
        assert!(area_calc.total_area() > 0.0);
        assert!(perimeter_calc.total_perimeter() > 0.0);
    }
}
