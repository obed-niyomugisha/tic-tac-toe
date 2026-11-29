use std::io;

enum Cell {
    Empty,
    X,
    O,
}

impl Cell {
    fn display(&self) -> String {
        match self {
            Self::Empty => String::from(" "),
            Self::X => String::from("X"),
            Self::O => String::from("O"),
        }
    }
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
}

fn main() {
    let game = Game::new();
    print_board(&game.cells);

    let mut input = String::new();
    println!("\nEnter a position (0-2)(0-2):");

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read your input!");

    let input = validate_input(&input.trim());
    println!("{:?}", input);
}

fn print_board(cells: &[[Cell; 3]; 3]) {
    for row in 0..3 {
        let col = &cells[row];

        println!(
            " {} | {} | {} ",
            col[0].display(),
            col[1].display(),
            col[2].display()
        );

        if row != 2 {
            println!("---+---+---")
        }
    }
}

fn validate_input(input: &str) -> Result<(u8, u8), &str> {
    if input.chars().count() != 2 {
        return Err("Your input should be exactly 2 characters long!");
    }

    match input.parse::<u8>() {
        Ok(value) => {
            let num1 = if value < 10 { 0 } else { value / 10 };
            let num2 = value % 10;

            if num1 > 2 || num2 > 2 {
                return Err("The value range should be 0-2");
            }

            Ok((num1, num2))
        }
        Err(_) => Err("Your input should be a number. For example 01!"),
    }
}
