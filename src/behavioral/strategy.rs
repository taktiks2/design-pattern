//! Strategyパターン
//!
//! アルゴリズムのファミリーを定義し、それぞれをカプセル化して交換可能にするパターン
//!
//! ## Strategyパターンの価値
//!
//! ### 1. アルゴリズムを実行時に切り替え可能にする
//! - 同じ処理でも、状況に応じて異なるアルゴリズムを使いたい場合に有効
//! - if/else や match で分岐するよりも保守性が高い
//!
//! ### 2. Open/Closed原則を実現
//! - 新しいアルゴリズムを追加する際、既存コードを変更する必要がない
//! - 新しいStrategyを追加するだけで機能拡張が可能
//!
//! ### 3. 実世界での具体例
//!
//! #### ケース1: ゲームの敵AIの戦略
//! ```
//! 問題: 敵の行動パターンを難易度や状況に応じて変更したい
//!
//! Strategy を使用:
//!   - AttackStrategy トレイト
//!   - AggressiveStrategy（積極的に攻撃）
//!   - DefensiveStrategy（防御優先）
//!   - RandomStrategy（ランダムに行動）
//!
//! → 実行時に敵の戦略を切り替えて、ゲームプレイを多様化
//! ```
//!
//! ## SOLID原則との関係
//! - **開放閉鎖原則 (OCP)**: 新しい戦略を追加しても既存コードは変更不要
//! - **依存性逆転原則 (DIP)**: 具象ではなく抽象（トレイト）に依存

/// 攻撃戦略のトレイト
pub trait AttackStrategy {
    fn execute(&self) -> String;
}

/// 積極的な攻撃戦略
pub struct AggressiveAttack;

impl AttackStrategy for AggressiveAttack {
    fn execute(&self) -> String {
        "積極的に攻撃！全力で突撃します！".to_string()
    }
}

/// 防御的な攻撃戦略
pub struct DefensiveAttack;

impl AttackStrategy for DefensiveAttack {
    fn execute(&self) -> String {
        "防御を固めつつ慎重に攻撃".to_string()
    }
}

/// バランス型の攻撃戦略
pub struct BalancedAttack;

impl AttackStrategy for BalancedAttack {
    fn execute(&self) -> String {
        "バランスを保ちながら攻撃".to_string()
    }
}

/// 敵キャラクター
/// 戦略パターンを使用して、攻撃方法を動的に変更可能
pub struct Enemy {
    name: String,
    strategy: Box<dyn AttackStrategy>,
}

impl Enemy {
    pub fn new(name: &str, strategy: Box<dyn AttackStrategy>) -> Self {
        Enemy {
            name: name.to_string(),
            strategy,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn perform_attack(&self) -> String {
        format!("{} の行動: {}", self.name, self.strategy.execute())
    }

    pub fn set_strategy(&mut self, strategy: Box<dyn AttackStrategy>) {
        self.strategy = strategy;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_aggressive_attack() {
        // 積極的な攻撃戦略のテスト
        let strategy = AggressiveAttack;
        let result = strategy.execute();
        
        assert!(result.contains("積極的"));
    }

    #[test]
    fn test_defensive_attack() {
        // 防御的な攻撃戦略のテスト
        let strategy = DefensiveAttack;
        let result = strategy.execute();
        
        assert!(result.contains("防御"));
    }

    #[test]
    fn test_balanced_attack() {
        // バランス型攻撃戦略のテスト
        let strategy = BalancedAttack;
        let result = strategy.execute();
        
        assert!(result.contains("バランス"));
    }

    #[test]
    fn test_enemy_with_aggressive_strategy() {
        // 敵キャラクターが積極的戦略を使用
        let strategy = Box::new(AggressiveAttack);
        let enemy = Enemy::new("オーク", strategy);
        
        assert_eq!(enemy.name(), "オーク");
        let action = enemy.perform_attack();
        assert!(action.contains("積極的"));
    }

    #[test]
    fn test_enemy_with_defensive_strategy() {
        // 敵キャラクターが防御的戦略を使用
        let strategy = Box::new(DefensiveAttack);
        let enemy = Enemy::new("ゴブリン", strategy);
        
        assert_eq!(enemy.name(), "ゴブリン");
        let action = enemy.perform_attack();
        assert!(action.contains("防御"));
    }

    #[test]
    fn test_strategy_switching() {
        // 戦略の切り替えテスト
        let mut enemy = Enemy::new("ドラゴン", Box::new(AggressiveAttack));
        
        // 最初は積極的
        let first_action = enemy.perform_attack();
        assert!(first_action.contains("積極的"));
        
        // 戦略を防御的に変更
        enemy.set_strategy(Box::new(DefensiveAttack));
        let second_action = enemy.perform_attack();
        assert!(second_action.contains("防御"));
    }

    #[test]
    fn test_different_enemies_different_strategies() {
        // 複数の敵が異なる戦略を使用
        let enemies = vec![
            Enemy::new("スライム", Box::new(BalancedAttack)),
            Enemy::new("オーガ", Box::new(AggressiveAttack)),
            Enemy::new("トータス", Box::new(DefensiveAttack)),
        ];
        
        // 各敵が異なる攻撃パターンを持つことを確認
        let actions: Vec<String> = enemies.iter()
            .map(|e| e.perform_attack())
            .collect();
        
        assert!(actions[0].contains("バランス"));
        assert!(actions[1].contains("積極的"));
        assert!(actions[2].contains("防御"));
    }
}
