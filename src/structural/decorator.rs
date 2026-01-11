//! Decoratorパターン
//!
//! オブジェクトに動的に新しい機能を追加するパターン

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_coffee() {
        let coffee = SimpleCoffee::new();
        assert_eq!(coffee.cost(), 100);
        assert_eq!(coffee.description(), "Simple Coffee");
    }

    #[test]
    fn test_coffee_with_milk() {
        let coffee = SimpleCoffee::new();
        let coffee_with_milk = MilkDecorator::new(Box::new(coffee));
        assert_eq!(coffee_with_milk.cost(), 150); // 100 + 50
        assert_eq!(coffee_with_milk.description(), "Simple Coffee, Milk");
    }

    #[test]
    fn test_coffee_with_sugar() {
        let coffee = SimpleCoffee::new();
        let coffee_with_sugar = SugarDecorator::new(Box::new(coffee));
        assert_eq!(coffee_with_sugar.cost(), 120); // 100 + 20
        assert_eq!(coffee_with_sugar.description(), "Simple Coffee, Sugar");
    }

    #[test]
    fn test_coffee_with_whip() {
        let coffee = SimpleCoffee::new();
        let coffee_with_whip = WhipDecorator::new(Box::new(coffee));
        assert_eq!(coffee_with_whip.cost(), 170); // 100 + 70
        assert_eq!(coffee_with_whip.description(), "Simple Coffee, Whipped Cream");
    }

    #[test]
    fn test_coffee_with_multiple_decorators() {
        let coffee = SimpleCoffee::new();
        let coffee = MilkDecorator::new(Box::new(coffee));
        let coffee = SugarDecorator::new(Box::new(coffee));
        assert_eq!(coffee.cost(), 170); // 100 + 50 + 20
        assert_eq!(coffee.description(), "Simple Coffee, Milk, Sugar");
    }

    #[test]
    fn test_coffee_with_all_decorators() {
        let coffee = SimpleCoffee::new();
        let coffee = MilkDecorator::new(Box::new(coffee));
        let coffee = SugarDecorator::new(Box::new(coffee));
        let coffee = WhipDecorator::new(Box::new(coffee));
        assert_eq!(coffee.cost(), 240); // 100 + 50 + 20 + 70
        assert_eq!(coffee.description(), "Simple Coffee, Milk, Sugar, Whipped Cream");
    }

    #[test]
    fn test_double_milk() {
        let coffee = SimpleCoffee::new();
        let coffee = MilkDecorator::new(Box::new(coffee));
        let coffee = MilkDecorator::new(Box::new(coffee));
        assert_eq!(coffee.cost(), 200); // 100 + 50 + 50
        assert_eq!(coffee.description(), "Simple Coffee, Milk, Milk");
    }

    #[test]
    fn test_decorator_order_matters_for_description() {
        let coffee1 = SimpleCoffee::new();
        let coffee1 = MilkDecorator::new(Box::new(coffee1));
        let coffee1 = SugarDecorator::new(Box::new(coffee1));

        let coffee2 = SimpleCoffee::new();
        let coffee2 = SugarDecorator::new(Box::new(coffee2));
        let coffee2 = MilkDecorator::new(Box::new(coffee2));

        // 価格は同じ
        assert_eq!(coffee1.cost(), coffee2.cost());
        // 説明は順序が反映される
        assert_eq!(coffee1.description(), "Simple Coffee, Milk, Sugar");
        assert_eq!(coffee2.description(), "Simple Coffee, Sugar, Milk");
    }
}
