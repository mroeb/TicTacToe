use anyhow::Result;
use macroquad::{prelude::*, ui};

fn minimax_winner(board: &[Cell; 9]) -> Option<Cell> {
    const LINES: [[usize; 3]; 8] = [
        [0, 1, 2],
        [3, 4, 5],
        [6, 7, 8],
        [0, 3, 6],
        [1, 4, 7],
        [2, 5, 8],
        [0, 4, 8],
        [2, 4, 6],
    ];
    for [a, b, c] in LINES {
        if board[a] != Cell::Empty && board[a] == board[b] && board[a] == board[c] {
            return Some(board[a]);
        }
    }
    None
}

fn minimax(board: &mut [Cell; 9], is_maximizing: bool) -> i32 {
    match minimax_winner(board) {
        Some(Cell::O) => return 1,
        Some(Cell::X) => return -1,
        _ => {}
    }
    if board.iter().all(|c| *c != Cell::Empty) {
        return 0;
    }

    let mut best = if is_maximizing { i32::MIN } else { i32::MAX };

    for i in 0..9 {
        if board[i] != Cell::Empty {
            continue;
        }
        board[i] = if is_maximizing { Cell::O } else { Cell::X };
        let score = minimax(board, !is_maximizing);
        board[i] = Cell::Empty;
        best = if is_maximizing {
            best.max(score)
        } else {
            best.min(score)
        };
    }
    best
}

/// Returns the best move index for the O player (maximizer).
fn best_move(board: &[Cell; 9]) -> Option<usize> {
    let mut best_score = i32::MIN;
    let mut best_idx = None;
    let mut board = *board;

    for i in 0..9 {
        if board[i] != Cell::Empty {
            continue;
        }
        board[i] = Cell::O;
        let score = minimax(&mut board, false);
        board[i] = Cell::Empty;
        if score > best_score {
            best_score = score;
            best_idx = Some(i);
        }
    }
    best_idx
}

fn conf() -> Conf {
    Conf {
        window_title: "TicTacToe".to_string(),
        window_height: 500,
        window_width: 500,
        window_resizable: false,

        ..Default::default()
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Cell {
    Empty,
    X,
    O,
}

#[derive(Debug)]
struct Game {
    board: [Cell; 9],
    current_player: Cell,
    winner: Option<Cell>,
    draw: bool,
    winning_line: Option<[usize; 3]>,
    ai_enabled: bool,
    ai_needs_move: bool,
}

impl Game {
    fn new(ai_enabled: bool) -> Self {
        Self {
            board: [Cell::Empty; 9],
            current_player: Cell::X,
            winner: None,
            draw: false,
            winning_line: None,
            ai_enabled,
            ai_needs_move: false,
        }
    }

    fn make_move(&mut self, index: usize) {
        if self.winner.is_some() || self.draw || self.board[index] != Cell::Empty {
            return;
        }

        self.board[index] = self.current_player;
        self.check_winner();
        if self.winner.is_none() && !self.draw {
            self.current_player = match self.current_player {
                Cell::X => Cell::O,
                Cell::O => Cell::X,
                Cell::Empty => Cell::X,
            };
            if self.ai_enabled && self.current_player == Cell::O {
                self.ai_needs_move = true;
            }
        }
    }

    fn tick_ai(&mut self) {
        if !self.ai_needs_move {
            return;
        }
        self.ai_needs_move = false;
        if let Some(idx) = best_move(&self.board) {
            self.board[idx] = Cell::O;
            self.check_winner();
            if self.winner.is_none() && !self.draw {
                self.current_player = Cell::X;
            }
        }
    }

    fn check_winner(&mut self) {
        let lines = [
            [0, 1, 2],
            [3, 4, 5],
            [6, 7, 8],
            [0, 3, 6],
            [1, 4, 7],
            [2, 5, 8],
            [0, 4, 8],
            [2, 4, 6],
        ];

        for line in lines {
            let [a, b, c] = line;

            if self.board[a] != Cell::Empty
                && self.board[a] == self.board[b]
                && self.board[a] == self.board[c]
            {
                self.winner = Some(self.board[a]);
                self.winning_line = Some(line);
                return;
            }
        }
        if self.board.iter().all(|c| *c != Cell::Empty) {
            self.draw = true;
        }
    }

    fn reset(&mut self) {
        let ai = self.ai_enabled;
        *self = Game::new(ai);
    }
}

#[macroquad::main(conf)]
async fn main() {
    let mut game = Game::new(true);

    let margin = 60.0_f32;
    let board_size = 380.0_f32;
    let cell_size = board_size / 3.0;
    let board_x = margin;
    let board_y = margin;

    let bg_color = Color::from_hex(0xF8F7F4);
    let line_color = Color::from_hex(0xCCCABE);
    let x_color = Color::from_hex(0x534AB7);
    let o_color = Color::from_hex(0xD85A30);
    let win_highlight = Color::from_rgba(83, 74, 183, 30);
    let btn_color = Color::from_hex(0xEEEDFE);
    let btn_text_color = Color::from_hex(0x3C3489);
    let text_color = Color::from_hex(0x2C2C2A);
    let muted_color = Color::from_hex(0x888780);

    loop {
        clear_background(bg_color);

        game.tick_ai();

        let mouse = mouse_position();
        let clicked = is_mouse_button_pressed(MouseButton::Left);

        for i in 1..3 {
            let x = board_x + i as f32 * cell_size;
            draw_line(x, board_y, x, board_y + board_size, 2.5, line_color);
            let y = board_y + i as f32 * cell_size;
            draw_line(board_x, y, board_x + board_size, y, 2.5, line_color);
        }

        if let Some(line) = game.winning_line {
            for idx in line {
                let col = (idx % 3) as f32;
                let row = (idx / 3) as f32;
                draw_rectangle(
                    board_x + col * cell_size + 2.0,
                    board_y + row * cell_size + 2.0,
                    cell_size - 4.0,
                    cell_size - 4.0,
                    win_highlight,
                );
            }
        }

        let player_can_click =
            !game.ai_needs_move && !(game.ai_enabled && game.current_player == Cell::O);

        for i in 0..9 {
            let col = (i % 3) as f32;
            let row = (i / 3) as f32;
            let cx = board_x + col * cell_size + cell_size / 2.0;
            let cy = board_y + row * cell_size + cell_size / 2.0;
            let cell_x = board_x + col * cell_size;
            let cell_y = board_y + row * cell_size;

            if game.board[i] == Cell::Empty
                && game.winner.is_none()
                && !game.draw
                && player_can_click
                && mouse.0 >= cell_x
                && mouse.0 < cell_x + cell_size
                && mouse.1 >= cell_y
                && mouse.1 < cell_y + cell_size
            {
                draw_rectangle(
                    cell_x + 2.0,
                    cell_y + 2.0,
                    cell_size - 4.0,
                    cell_size - 4.0,
                    Color::from_rgba(0, 0, 0, 12),
                );
                if clicked {
                    game.make_move(i);
                }
            }

            match game.board[i] {
                Cell::X => {
                    let pad = 28.0;
                    draw_line(cx - pad, cy - pad, cx + pad, cy + pad, 5.5, x_color);
                    draw_line(cx + pad, cy - pad, cx - pad, cy + pad, 5.5, x_color);
                }
                Cell::O => {
                    draw_circle_lines(cx, cy, 30.0, 5.5, o_color);
                }
                Cell::Empty => {}
            }
        }

        let status = if let Some(w) = game.winner {
            match w {
                Cell::X => "Player X wins!",
                Cell::O => "Player O wins!",
                Cell::Empty => "",
            }
        } else if game.draw {
            "It's a draw!"
        } else {
            match game.current_player {
                Cell::X => "Player X's turn",
                Cell::O => {
                    if game.ai_enabled {
                        "AI is thinking…"
                    } else {
                        "Player O's turn"
                    }
                }
                Cell::Empty => "",
            }
        };

        let font_size = 22.0;
        let status_dim = measure_text(status, None, font_size as u16, 1.0);
        let status_color = if game.winner == Some(Cell::O) {
            o_color
        } else if game.winner == Some(Cell::X) {
            x_color
        } else {
            text_color
        };
        draw_text(
            status,
            250.0 - status_dim.width / 2.0,
            32.0,
            font_size,
            status_color,
        );

        let btn_w = 130.0_f32;
        let btn_h = 36.0_f32;
        let btn_x = 250.0 - btn_w / 2.0;
        let btn_y = 452.0;
        let btn_hovered = mouse.0 >= btn_x
            && mouse.0 < btn_x + btn_w
            && mouse.1 >= btn_y
            && mouse.1 < btn_y + btn_h;

        draw_rectangle(
            btn_x,
            btn_y,
            btn_w,
            btn_h,
            if btn_hovered {
                Color::from_hex(0xCECBF6)
            } else {
                btn_color
            },
        );
        draw_rectangle_lines(btn_x, btn_y, btn_w, btn_h, 1.0, Color::from_hex(0xAFA9EC));

        let btn_label = "New Game";
        let btn_dim = measure_text(btn_label, None, 16, 1.0);
        draw_text(
            btn_label,
            btn_x + btn_w / 2.0 - btn_dim.width / 2.0,
            btn_y + btn_h / 2.0 + btn_dim.height / 2.0 - 2.0,
            16.0,
            btn_text_color,
        );
        if btn_hovered && clicked {
            game.reset();
        }

        let dot_y = 480.0;
        let x_active = game.current_player == Cell::X && game.winner.is_none() && !game.draw;
        let o_active = game.current_player == Cell::O && game.winner.is_none() && !game.draw;
        draw_circle(
            210.0,
            dot_y,
            if x_active { 5.0 } else { 3.5 },
            if x_active { x_color } else { muted_color },
        );
        draw_text(
            "X",
            218.0,
            dot_y + 5.0,
            14.0,
            if x_active { x_color } else { muted_color },
        );
        draw_circle(
            270.0,
            dot_y,
            if o_active { 5.0 } else { 3.5 },
            if o_active { o_color } else { muted_color },
        );
        draw_text(
            "O",
            278.0,
            dot_y + 5.0,
            14.0,
            if o_active { o_color } else { muted_color },
        );

        next_frame().await
    }
}
