//! Interpreterパターン
//!
//! 言語の文法を定義し、文を解釈・評価するパターン
//!
//! ## Interpreterパターンの価値
//!
//! ### 1. 独自の言語やDSLを実装できる
//! - 簡単な文法規則を定義
//! - 文を構文木として表現
//! - 構文木を評価して結果を得る
//!
//! ### 2. 文法の拡張が容易
//! - 新しい式を追加するだけ
//! - 既存の式を変更する必要がない
//!
//! ### 3. 実世界での具体例
//!
//! #### ケース1: 数式評価器
//! ```
//! 問題: "3 + 5 * 2" のような文字列を評価したい
//!
//! Interpreter を使用:
//!   - Number（数値）
//!   - Add（加算）
//!   - Multiply（乗算）
//!
//! → 構文木を構築して評価
//! ```
//!
//! #### ケース2: SQLのWHERE句
//! ```
//! "age > 18 AND country = 'Japan'" のような条件式を評価
//!
//! Interpreter を使用:
//!   - GreaterThan（比較）
//!   - Equals（等価）
//!   - And（論理積）
//!
//! → 複雑な条件を組み合わせて評価
//! ```
//!
//! ## SOLID原則との関係
//! - **開放閉鎖原則 (OCP)**: 新しい式を追加しても既存コードは変更不要
//! - **単一責任原則 (SRP)**: 各式クラスは1つの演算のみを担当

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_number_expression() {
        // 数値式の評価
        let expr = Number::new(42);
        assert_eq!(expr.interpret(), 42);
    }

    #[test]
    fn test_add_expression() {
        // 加算式の評価
        let expr = Add::new(
            Box::new(Number::new(3)),
            Box::new(Number::new(5)),
        );
        assert_eq!(expr.interpret(), 8);
    }

    #[test]
    fn test_subtract_expression() {
        // 減算式の評価
        let expr = Subtract::new(
            Box::new(Number::new(10)),
            Box::new(Number::new(3)),
        );
        assert_eq!(expr.interpret(), 7);
    }

    #[test]
    fn test_multiply_expression() {
        // 乗算式の評価
        let expr = Multiply::new(
            Box::new(Number::new(4)),
            Box::new(Number::new(5)),
        );
        assert_eq!(expr.interpret(), 20);
    }

    #[test]
    fn test_complex_expression() {
        // 複雑な式の評価: (3 + 5) * 2 = 16
        let add = Add::new(
            Box::new(Number::new(3)),
            Box::new(Number::new(5)),
        );
        
        let expr = Multiply::new(
            Box::new(add),
            Box::new(Number::new(2)),
        );
        
        assert_eq!(expr.interpret(), 16);
    }

    #[test]
    fn test_nested_expression() {
        // ネストした式の評価: 10 - (3 + 2) = 5
        let add = Add::new(
            Box::new(Number::new(3)),
            Box::new(Number::new(2)),
        );
        
        let expr = Subtract::new(
            Box::new(Number::new(10)),
            Box::new(add),
        );
        
        assert_eq!(expr.interpret(), 5);
    }

    #[test]
    fn test_boolean_expression_true() {
        // 真偽値式の評価: true
        let expr = BooleanConstant::new(true);
        assert_eq!(expr.evaluate(), true);
    }

    #[test]
    fn test_boolean_expression_false() {
        // 真偽値式の評価: false
        let expr = BooleanConstant::new(false);
        assert_eq!(expr.evaluate(), false);
    }

    #[test]
    fn test_and_expression() {
        // AND式の評価: true AND false = false
        let expr = AndExpression::new(
            Box::new(BooleanConstant::new(true)),
            Box::new(BooleanConstant::new(false)),
        );
        assert_eq!(expr.evaluate(), false);
    }

    #[test]
    fn test_or_expression() {
        // OR式の評価: true OR false = true
        let expr = OrExpression::new(
            Box::new(BooleanConstant::new(true)),
            Box::new(BooleanConstant::new(false)),
        );
        assert_eq!(expr.evaluate(), true);
    }

    #[test]
    fn test_complex_boolean_expression() {
        // 複雑な論理式: (true AND true) OR false = true
        let and = AndExpression::new(
            Box::new(BooleanConstant::new(true)),
            Box::new(BooleanConstant::new(true)),
        );
        
        let expr = OrExpression::new(
            Box::new(and),
            Box::new(BooleanConstant::new(false)),
        );
        
        assert_eq!(expr.evaluate(), true);
    }

    #[test]
    fn test_calculator() {
        // 計算機の評価: 2 * (3 + 4) = 14
        let calculator = Calculator::new();
        
        let inner = Add::new(
            Box::new(Number::new(3)),
            Box::new(Number::new(4)),
        );
        
        let result_expr = Multiply::new(
            Box::new(Number::new(2)),
            Box::new(inner),
        );
        
        let result = calculator.calculate(Box::new(result_expr));
        assert_eq!(result, 14);
    }
}
