//! Mementoパターン
//!
//! オブジェクトの状態を保存し、後で復元できるようにするパターン
//!
//! ## Mementoパターンの価値
//!
//! ### 1. カプセル化を保ったまま状態を保存
//! - オブジェクトの内部状態を外部に公開せずに保存
//! - プライベートなデータを守りながらスナップショットを作成
//!
//! ### 2. Undo/Redo機能の実装
//! - 複数の時点の状態を保存
//! - 任意の時点に戻ることが可能
//! - エディタやゲームのセーブ機能に最適
//!
//! ### 3. 実世界での具体例
//!
//! #### ケース1: テキストエディタ
//! ```
//! 問題: ユーザーが編集を取り消したい（Ctrl+Z）
//!
//! Memento を使用:
//!   - 各編集操作の前に状態を保存
//!   - Undoで以前の状態に復元
//!   - Redoで進んだ状態に移動
//!
//! → エディタの内部構造を公開せず、履歴管理を実現
//! ```
//!
//! ## SOLID原則との関係
//! - **単一責任原則 (SRP)**: 状態の保存/復元の責任を分離
//! - **開放閉鎖原則 (OCP)**: 新しいMementoタイプを追加可能

/// Memento: テキストエディタの状態を保存
#[derive(Clone)]
pub struct EditorMemento {
    text: String,
    cursor: usize,
}

impl EditorMemento {
    fn new(text: String, cursor: usize) -> Self {
        EditorMemento { text, cursor }
    }
}

/// Originator: テキストエディタ
pub struct TextEditor {
    text: String,
    cursor: usize,
}

impl TextEditor {
    pub fn new() -> Self {
        TextEditor {
            text: String::new(),
            cursor: 0,
        }
    }

    pub fn set_text(&mut self, text: String) {
        self.text = text;
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn set_cursor(&mut self, position: usize) {
        self.cursor = position;
    }

    pub fn cursor(&self) -> usize {
        self.cursor
    }

    /// 現在の状態を保存
    pub fn save(&self) -> EditorMemento {
        EditorMemento::new(self.text.clone(), self.cursor)
    }

    /// 以前の状態を復元
    pub fn restore(&mut self, memento: EditorMemento) {
        self.text = memento.text;
        self.cursor = memento.cursor;
    }
}

impl Default for TextEditor {
    fn default() -> Self {
        Self::new()
    }
}

/// Caretaker: 履歴管理
pub struct History {
    mementos: Vec<EditorMemento>,
    current_index: usize,
}

impl History {
    pub fn new() -> Self {
        History {
            mementos: Vec::new(),
            current_index: 0,
        }
    }

    pub fn save(&mut self, memento: EditorMemento) {
        // 現在の位置より後ろの履歴を削除
        self.mementos.truncate(self.current_index);
        
        self.mementos.push(memento);
        self.current_index = self.mementos.len();
    }

    pub fn undo(&mut self) -> Option<EditorMemento> {
        if self.current_index > 1 {
            self.current_index -= 1;
            self.mementos.get(self.current_index - 1).cloned()
        } else {
            None
        }
    }

    pub fn redo(&mut self) -> Option<EditorMemento> {
        if self.current_index < self.mementos.len() {
            let memento = self.mementos.get(self.current_index).cloned();
            self.current_index += 1;
            memento
        } else {
            None
        }
    }
}

impl Default for History {
    fn default() -> Self {
        Self::new()
    }
}

/// ゲームの状態を保存するMemento
#[derive(Clone)]
pub struct GameMemento {
    level: u32,
    score: u32,
}

impl GameMemento {
    fn new(level: u32, score: u32) -> Self {
        GameMemento { level, score }
    }
}

/// ゲームの状態
pub struct GameState {
    level: u32,
    score: u32,
}

impl GameState {
    pub fn new() -> Self {
        GameState {
            level: 1,
            score: 0,
        }
    }

    pub fn set_level(&mut self, level: u32) {
        self.level = level;
    }

    pub fn level(&self) -> u32 {
        self.level
    }

    pub fn set_score(&mut self, score: u32) {
        self.score = score;
    }

    pub fn score(&self) -> u32 {
        self.score
    }

    /// ゲームの状態を保存
    pub fn save(&self) -> GameMemento {
        GameMemento::new(self.level, self.score)
    }

    /// ゲームの状態を復元
    pub fn restore(&mut self, memento: GameMemento) {
        self.level = memento.level;
        self.score = memento.score;
    }
}

impl Default for GameState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_editor_save_and_restore() {
        // エディタの状態を保存・復元
        let mut editor = TextEditor::new();
        
        editor.set_text("最初のテキスト".to_string());
        let memento1 = editor.save();
        
        editor.set_text("2番目のテキスト".to_string());
        assert_eq!(editor.text(), "2番目のテキスト");
        
        // 最初の状態に復元
        editor.restore(memento1);
        assert_eq!(editor.text(), "最初のテキスト");
    }

    #[test]
    fn test_multiple_saves() {
        // 複数の状態を保存
        let mut editor = TextEditor::new();
        
        editor.set_text("状態1".to_string());
        let save1 = editor.save();
        
        editor.set_text("状態2".to_string());
        let save2 = editor.save();
        
        editor.set_text("状態3".to_string());
        assert_eq!(editor.text(), "状態3");
        
        // 状態2に復元
        editor.restore(save2);
        assert_eq!(editor.text(), "状態2");
        
        // 状態1に復元
        editor.restore(save1);
        assert_eq!(editor.text(), "状態1");
    }

    #[test]
    fn test_history_manager() {
        // 履歴管理
        let mut history = History::new();
        let mut editor = TextEditor::new();
        
        editor.set_text("バージョン1".to_string());
        history.save(editor.save());
        
        editor.set_text("バージョン2".to_string());
        history.save(editor.save());
        
        editor.set_text("バージョン3".to_string());
        history.save(editor.save());
        
        // Undo: バージョン3 → バージョン2
        if let Some(memento) = history.undo() {
            editor.restore(memento);
            assert_eq!(editor.text(), "バージョン2");
        }
        
        // さらにUndo: バージョン2 → バージョン1
        if let Some(memento) = history.undo() {
            editor.restore(memento);
            assert_eq!(editor.text(), "バージョン1");
        }
    }

    #[test]
    fn test_game_save() {
        // ゲームのセーブ機能
        let mut game = GameState::new();
        
        game.set_level(1);
        game.set_score(100);
        let save1 = game.save();
        
        game.set_level(5);
        game.set_score(500);
        assert_eq!(game.level(), 5);
        assert_eq!(game.score(), 500);
        
        // セーブポイントに戻る
        game.restore(save1);
        assert_eq!(game.level(), 1);
        assert_eq!(game.score(), 100);
    }

    #[test]
    fn test_empty_editor() {
        // 空のエディタ
        let editor = TextEditor::new();
        assert_eq!(editor.text(), "");
    }

    #[test]
    fn test_cursor_position_saved() {
        // カーソル位置も保存
        let mut editor = TextEditor::new();
        
        editor.set_text("Hello".to_string());
        editor.set_cursor(3);
        let memento = editor.save();
        
        editor.set_cursor(5);
        assert_eq!(editor.cursor(), 5);
        
        editor.restore(memento);
        assert_eq!(editor.cursor(), 3);
    }
}
