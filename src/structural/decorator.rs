//! Decoratorパターン
//!
//! オブジェクトに動的に新しい機能を追加するパターン

/// コーヒーのトレイト
pub trait Coffee {
    fn cost(&self) -> u32;
    fn description(&self) -> String;
}

/// シンプルなコーヒー（基本実装）
pub struct SimpleCoffee;

impl SimpleCoffee {
    pub fn new() -> Self {
        SimpleCoffee
    }
}

impl Coffee for SimpleCoffee {
    fn cost(&self) -> u32 {
        100
    }

    fn description(&self) -> String {
        "Simple Coffee".to_string()
    }
}

/// ミルクデコレーター
pub struct MilkDecorator {
    coffee: Box<dyn Coffee>,
}

impl MilkDecorator {
    pub fn new(coffee: Box<dyn Coffee>) -> Self {
        MilkDecorator { coffee }
    }
}

impl Coffee for MilkDecorator {
    fn cost(&self) -> u32 {
        self.coffee.cost() + 50
    }

    fn description(&self) -> String {
        format!("{}, Milk", self.coffee.description())
    }
}

/// 砂糖デコレーター
pub struct SugarDecorator {
    coffee: Box<dyn Coffee>,
}

impl SugarDecorator {
    pub fn new(coffee: Box<dyn Coffee>) -> Self {
        SugarDecorator { coffee }
    }
}

impl Coffee for SugarDecorator {
    fn cost(&self) -> u32 {
        self.coffee.cost() + 20
    }

    fn description(&self) -> String {
        format!("{}, Sugar", self.coffee.description())
    }
}

/// ホイップクリームデコレーター
pub struct WhipDecorator {
    coffee: Box<dyn Coffee>,
}

impl WhipDecorator {
    pub fn new(coffee: Box<dyn Coffee>) -> Self {
        WhipDecorator { coffee }
    }
}

impl Coffee for WhipDecorator {
    fn cost(&self) -> u32 {
        self.coffee.cost() + 70
    }

    fn description(&self) -> String {
        format!("{}, Whipped Cream", self.coffee.description())
    }
}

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
