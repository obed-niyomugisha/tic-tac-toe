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

        true
    }

    fn winner(&self) -> bool {
        for index in 0..3 {
            let mut row_product = 1;
            let mut column_product = 1;

            for cell_index in 0..3 {
                row_product *= match self.cells[index][cell_index] {
                    Cell::Empty => 0,
                    Cell::O => 2,
                    Cell::X => 3,
                };

                column_product *= match self.cells[cell_index][index] {
                    Cell::Empty => 0,
                    Cell::O => 2,
                    Cell::X => 3,
                };
            }

            if row_product == 8 || row_product == 27 {
                return true;
            }

            if column_product == 8 || column_product == 27 {
                return true;
            }
        }

        let mut diagonal_product = 1;
        let mut other_diagonal_product = 1;

        for index in 0..3 {
            diagonal_product *= match self.cells[index][index] {
                Cell::Empty => 0,
                Cell::O => 2,
                Cell::X => 3,
            };

            other_diagonal_product *= match self.cells[index][2 - index] {
                Cell::Empty => 0,
                Cell::O => 2,
                Cell::X => 3,
            };
        }

        diagonal_product == 8
            || diagonal_product == 27
            || other_diagonal_product == 8
            || other_diagonal_product == 27
    }

    fn validate_input(&self, input: &str) -> Result<(usize, usize), &str> {
        match input.parse::<usize>() {
            Ok(value) => {
                if !(1..=9).contains(&value) {
                    return Err("Your input should be in range: 1-9");
                }

                let row_index = (value - 1) / 3;
                let col_index = (value - 1) % 3;

                if matches!(self.cells[row_index][col_index], Cell::Empty) {
                    Ok((row_index, col_index))
                } else {
                    Err("Cell not found, or alredy occupied")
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

                if game.is_board_full() {
                    println!("\nThat's a draw!\n");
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
