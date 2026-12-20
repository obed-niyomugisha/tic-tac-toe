use colored::Colorize;

#[derive(Copy, Clone)]
enum Cell {
    Empty,
    X,
    O,
}

struct Game {
    cells: [[Cell; 3]; 3],
}

impl Game {
    fn new() -> Self {
        Self {
            cells: [[Cell::Empty; 3]; 3],
        }
    }

    fn print_board(&self) {
        for (row_index, row) in self.cells.iter().enumerate() {
            for (col_index, col) in row.iter().enumerate() {
                let cell_fill = match col {
                    Cell::Empty => {
                        let pos = (3 * row_index) + 1 + col_index;
                        &pos.to_string().italic().clear()
                    }
                    Cell::O => &"O".bold().blue(),
                    Cell::X => &"X".bold().red(),
                };

                print!(" {} ", cell_fill);

                if col_index != 2 {
                    print!("|")
                } else {
                    println!();
                }
            }

            if row_index != 2 {
                println!("---+---+---")
            }
        }
    }

    fn human_place(&mut self, pos: (usize, usize)) {
        self.cells[pos.0][pos.1] = Cell::O;
    }

    fn machine_place(&mut self) {
        let pos = self.get_random_empty_cell();
        self.cells[pos.0][pos.1] = Cell::X;
    }

    fn get_random_empty_cell(&self) -> (usize, usize) {
        loop {
            match self.validate_input(&rand::random_range(1..=9).to_string()) {
                Ok(value) => return value,
                Err(_) => continue,
            }
        }
    }

    fn is_board_full(&self) -> bool {
        for row in self.cells.iter() {
            for cell in row.iter() {
                if matches!(cell, Cell::Empty) {
                    return false;
                }
            }
        }

        return true;
    }

    fn winner(&self) -> bool {
        for index in 0..3 {
            let mut product = 1;

            for cell in self.cells[index] {
                product *= match cell {
                    Cell::Empty => 0,
                    Cell::O => 2,
                    Cell::X => 3,
                }
            }

            if product == 8 || product == 27 {
                return true;
            } else {
                continue;
            }
        }

        for col_index in 0..3 {
            let mut product = 1;

            for index in 0..3 {
                product *= match self.cells[index][col_index] {
                    Cell::Empty => 0,
                    Cell::O => 2,
                    Cell::X => 3,
                }
            }

            if product == 8 || product == 27 {
                return true;
            } else {
                continue;
            }
        }

        let mut product = 1;

        for row_index in 0..3 {
            for col_index in 0..3 {
                if row_index != col_index {
                    continue;
                }

                product *= match self.cells[row_index][col_index] {
                    Cell::Empty => 0,
                    Cell::O => 2,
                    Cell::X => 3,
                }
            }
        }

        if product == 8 || product == 27 {
            return true;
        }

        let mut product = 1;

        for row_index in 0..3 {
            for col_index in 0..3 {
                if row_index + col_index != 2 {
                    continue;
                }

                product *= match self.cells[row_index][col_index] {
                    Cell::Empty => 0,
                    Cell::O => 2,
                    Cell::X => 3,
                }
            }
        }

        if product == 8 || product == 27 {
            return true;
        }

        return false;
    }

    fn validate_input(&self, input: &str) -> Result<(usize, usize), &str> {
        match input.parse::<usize>() {
            Ok(value) => {
                if value < 1 || value > 9 {
                    return Err("Your input should be in range: 1-9");
                }

                let row_index = (value - 1) / 3;
                let col_index = (value - 1) % 3;

                if matches!(self.cells[row_index][col_index], Cell::Empty) {
                    return Ok((row_index, col_index));
                } else {
                    return Err("Cell not found, or alredy occupied");
                }
            }
            Err(_) => Err("Your input should be a valid positive number."),
        }
    }
}

fn main() {
    let mut game = Game::new();
    game.print_board();

    loop {
        let mut input = String::new();
        println!("\nEnter a position:");

        std::io::stdin()
            .read_line(&mut input)
            .expect("Failed to read your input!");

        let input = game.validate_input(input.trim());

        match input {
            Ok(value) => {
                game.human_place(value);

                if game.winner() {
                    println!("\nYou won!\n");
                    game.print_board();
                    break;
                }

                if game.is_board_full() {
                    println!("\nThat's a draw!\n");
                    game.print_board();
                    break;
                }

                game.machine_place();

                if game.winner() {
                    println!("\nMachine won!\n");
                    game.print_board();
                    break;
                }

                println!();
                game.print_board();
            }
            Err(err) => println!("\n{}", err),
        }
    }
}
