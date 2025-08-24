use eframe::{self, egui};

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "Tic Tac Toe",
        options,
        Box::new(|_cc| Box::new(TicTacToeApp::default())),
    )
}

struct TicTacToeApp {
    game: Game,
}

impl Default for TicTacToeApp {
    fn default() -> Self {
        Self {
            game: Game::new(),
        }
    }
}

impl eframe::App for TicTacToeApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Tic Tac Toe");

            for r in 0..3 {
                ui.horizontal(|ui| {
                    for c in 0..3 {
                        let label = match self.game.board[r][c] {
                            Some(player) => player.to_string(),
                            None => "".to_string(),
                        };
                        let response = ui.add_sized([100.0, 100.0], egui::Button::new(label));
                        if response.clicked() {
                            self.game.make_move(r, c);
                        }
                    }
                });
            }

            if let Some(winner) = self.game.winner {
                ui.label(format!("Player {} wins!", winner));
            } else if self.game.is_draw() {
                ui.label("It's a draw!");
            } else {
                ui.label(format!("Player {}'s turn", self.game.current_player));
            }

            if ui.button("New Game").clicked() {
                self.game = Game::new();
            }
        });
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Player {
    X,
    O,
}

impl std::fmt::Display for Player {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Player::X => write!(f, "X"),
            Player::O => write!(f, "O"),
        }
    }
}

struct Game {
    board: [[Option<Player>; 3]; 3],
    current_player: Player,
    winner: Option<Player>,
}

impl Game {
    fn new() -> Self {
        Self {
            board: [[None; 3]; 3],
            current_player: Player::X,
            winner: None,
        }
    }

    fn make_move(&mut self, row: usize, col: usize) {
        if self.winner.is_none() && self.board[row][col].is_none() {
            self.board[row][col] = Some(self.current_player);
            if self.check_win() {
                self.winner = Some(self.current_player);
            } else {
                self.current_player = match self.current_player {
                    Player::X => Player::O,
                    Player::O => Player::X,
                };
            }
        }
    }

    fn check_win(&self) -> bool {
        // Check rows
        for r in 0..3 {
            if self.board[r][0].is_some() && self.board[r][0] == self.board[r][1] && self.board[r][1] == self.board[r][2] {
                return true;
            }
        }

        // Check columns
        for c in 0..3 {
            if self.board[0][c].is_some() && self.board[0][c] == self.board[1][c] && self.board[1][c] == self.board[2][c] {
                return true;
            }
        }

        // Check diagonals
        if self.board[0][0].is_some() && self.board[0][0] == self.board[1][1] && self.board[1][1] == self.board[2][2] {
            return true;
        }
        if self.board[0][2].is_some() && self.board[0][2] == self.board[1][1] && self.board[1][1] == self.board[2][0] {
            return true;
        }

        false
    }

    fn is_draw(&self) -> bool {
        self.winner.is_none() && self.board.iter().all(|row| row.iter().all(|cell| cell.is_some()))
    }
}