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

use std::f64::consts::PI;

/// 図形のVisitorトレイト
pub trait ShapeVisitor {
    fn visit_circle(&mut self, circle: &Circle);
    fn visit_rectangle(&mut self, rectangle: &Rectangle);
    fn visit_triangle(&mut self, triangle: &Triangle);
}

/// 図形のトレイト
pub trait Shape {
    fn accept(&self, visitor: &mut dyn ShapeVisitor);
}

/// 円
pub struct Circle {
    radius: f64,
}

impl Circle {
    pub fn new(radius: f64) -> Self {
        Circle { radius }
    }

    pub fn radius(&self) -> f64 {
        self.radius
    }
}

impl Shape for Circle {
    fn accept(&self, visitor: &mut dyn ShapeVisitor) {
        visitor.visit_circle(self);
    }
}

/// 長方形
pub struct Rectangle {
    width: f64,
    height: f64,
}

impl Rectangle {
    pub fn new(width: f64, height: f64) -> Self {
        Rectangle { width, height }
    }

    pub fn width(&self) -> f64 {
        self.width
    }

    pub fn height(&self) -> f64 {
        self.height
    }
}

impl Shape for Rectangle {
    fn accept(&self, visitor: &mut dyn ShapeVisitor) {
        visitor.visit_rectangle(self);
    }
}

/// 三角形
pub struct Triangle {
    base: f64,
    height: f64,
}

impl Triangle {
    pub fn new(base: f64, height: f64) -> Self {
        Triangle { base, height }
    }

    pub fn base(&self) -> f64 {
        self.base
    }

    pub fn height(&self) -> f64 {
        self.height
    }
}

impl Shape for Triangle {
    fn accept(&self, visitor: &mut dyn ShapeVisitor) {
        visitor.visit_triangle(self);
    }
}

/// 面積計算Visitor
pub struct AreaCalculator {
    total: f64,
}

impl AreaCalculator {
    pub fn new() -> Self {
        AreaCalculator { total: 0.0 }
    }

    pub fn total_area(&self) -> f64 {
        self.total
    }
}

impl Default for AreaCalculator {
    fn default() -> Self {
        Self::new()
    }
}

impl ShapeVisitor for AreaCalculator {
    fn visit_circle(&mut self, circle: &Circle) {
        let area = PI * circle.radius() * circle.radius();
        self.total += area;
    }

    fn visit_rectangle(&mut self, rectangle: &Rectangle) {
        let area = rectangle.width() * rectangle.height();
        self.total += area;
    }

    fn visit_triangle(&mut self, triangle: &Triangle) {
        let area = triangle.base() * triangle.height() / 2.0;
        self.total += area;
    }
}

/// 周囲の長さ計算Visitor
pub struct PerimeterCalculator {
    total: f64,
}

impl PerimeterCalculator {
    pub fn new() -> Self {
        PerimeterCalculator { total: 0.0 }
    }

    pub fn total_perimeter(&self) -> f64 {
        self.total
    }
}

impl Default for PerimeterCalculator {
    fn default() -> Self {
        Self::new()
    }
}

impl ShapeVisitor for PerimeterCalculator {
    fn visit_circle(&mut self, circle: &Circle) {
        let perimeter = 2.0 * PI * circle.radius();
        self.total += perimeter;
    }

    fn visit_rectangle(&mut self, rectangle: &Rectangle) {
        let perimeter = 2.0 * (rectangle.width() + rectangle.height());
        self.total += perimeter;
    }

    fn visit_triangle(&mut self, triangle: &Triangle) {
        // 簡略化: 直角三角形と仮定
        let hypotenuse = (triangle.base().powi(2) + triangle.height().powi(2)).sqrt();
        let perimeter = triangle.base() + triangle.height() + hypotenuse;
        self.total += perimeter;
    }
}

/// ファイルシステムのVisitorトレイト
pub trait FileSystemVisitor {
    fn visit_file(&mut self, file: &File);
    fn visit_directory(&mut self, directory: &Directory);
}

/// ファイルシステム要素のトレイト
pub trait FileSystemElement {
    fn accept(&mut self, visitor: &mut dyn FileSystemVisitor);
}

/// ファイル
pub struct File {
    name: String,
    size: usize,
}

impl File {
    pub fn new(name: String, size: usize) -> Self {
        File { name, size }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn size(&self) -> usize {
        self.size
    }
}

impl FileSystemElement for File {
    fn accept(&mut self, visitor: &mut dyn FileSystemVisitor) {
        visitor.visit_file(self);
    }
}

/// ディレクトリ
pub struct Directory {
    name: String,
    children: Vec<Box<dyn FileSystemElement>>,
}

impl Directory {
    pub fn new(name: String) -> Self {
        Directory {
            name,
            children: Vec::new(),
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn add(&mut self, element: Box<dyn FileSystemElement>) {
        self.children.push(element);
    }
}

impl FileSystemElement for Directory {
    fn accept(&mut self, visitor: &mut dyn FileSystemVisitor) {
        visitor.visit_directory(self);
        for child in &mut self.children {
            child.accept(visitor);
        }
    }
}

/// ファイルサイズ計算Visitor
pub struct FileSizeCalculator {
    total: usize,
}

impl FileSizeCalculator {
    pub fn new() -> Self {
        FileSizeCalculator { total: 0 }
    }

    pub fn total_size(&self) -> usize {
        self.total
    }
}

impl Default for FileSizeCalculator {
    fn default() -> Self {
        Self::new()
    }
}

impl FileSystemVisitor for FileSizeCalculator {
    fn visit_file(&mut self, file: &File) {
        self.total += file.size();
    }

    fn visit_directory(&mut self, _directory: &Directory) {
        // ディレクトリ自体のサイズは無視
    }
}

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
        let mut file1 = File::new("document.txt".to_string(), 1024);
        let mut file2 = File::new("image.jpg".to_string(), 2048);
        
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
