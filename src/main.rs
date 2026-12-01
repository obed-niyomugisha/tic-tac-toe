use colored::Colorize;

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
            cells: [
                [Cell::O, Cell::Empty, Cell::X],
                [Cell::Empty, Cell::O, Cell::Empty],
                [Cell::Empty, Cell::X, Cell::X],
            ],
        }
    }

    fn print_board(&self) {
        let mut empty_cell_count = 0;

        for (index, row) in self.cells.iter().enumerate() {
            for (index, col) in row.iter().enumerate() {
                let cell_fill = match col {
                    Cell::Empty => {
                        empty_cell_count += 1;
                        &empty_cell_count.to_string().italic().clear()
                    }
                    Cell::O => &"O".bold().blue(),
                    Cell::X => &"X".bold().red(),
                };

                print!(" {} ", cell_fill);

                if index != 2 {
                    print!("|")
                } else {
                    println!();
                }
            }

            if index != 2 {
                println!("---+---+---")
            }
        }
    }

    fn human_place(&mut self, pos: (usize, usize)) {
        self.cells[pos.0][pos.1] = Cell::O;
    }

    fn machine_place(&mut self) {
        let pos = self.get_random_empty_cell();
        self.cells[pos.0][pos.1] = Cell::O;
    }

    fn get_random_empty_cell(&self) -> (usize, usize) {
        loop {
            match self.validate_input(&rand::random_range(1..=9).to_string()) {
                Ok(value) => return value,
                Err(_) => continue,
            }
        }
    }

    fn validate_input(&self, input: &str) -> Result<(usize, usize), &str> {
        match input.parse::<usize>() {
            Ok(value) => {
                let mut counter = 0;
                let mut result: Option<(usize, usize)> = None;

                for (row_index, cells) in self.cells.iter().enumerate() {
                    for (col_index, cell) in cells.iter().enumerate() {
                        if matches!(cell, Cell::Empty) {
                            counter += 1;

                            if counter == value {
                                result = Some((row_index, col_index));
                                break;
                            }
                        }
                    }
                }

                match result {
                    Some(value) => Ok(value),
                    None => Err("Cell not found."),
                }
            }
            Err(_) => Err("Your input should be a valid positive number."),
        }
    }
}

fn main() {
    let mut game = Game::new();
    game.print_board();

    let mut input = String::new();
    println!("\nEnter a position:");

    std::io::stdin()
        .read_line(&mut input)
        .expect("Failed to read your input!");

    let input = game.validate_input(input.trim());

    match input {
        Ok(value) => {
            game.human_place(value);
            println!("\nYou:");
            game.print_board();

            game.machine_place();
            println!("\nMachine:");
            game.print_board();
        }
        Err(err) => println!("\n{}", err),
    }
}
