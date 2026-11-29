enum Cell {
    Empty,
    X,
    O,
}

impl Cell {
    fn display(&self) -> &str {
        match self {
            Self::Empty => " ",
            Self::X => "X",
            Self::O => "O",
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

    fn print_board(&self) {
        for (index, row) in self.cells.iter().enumerate() {
            let [col0, col1, col2] = row;

            println!(
                " {} | {} | {} ",
                col0.display(),
                col1.display(),
                col2.display()
            );

            if index != 2 {
                println!("---+---+---")
            }
        }
    }

    fn place(&mut self, pos: (usize, usize), is_machine: bool) {
        self.cells[pos.0][pos.1] = if is_machine { Cell::X } else { Cell::O };
    }

    fn is_cell_empty(&self, pos: &(usize, usize)) -> bool {
        match self.cells[pos.0][pos.1] {
            Cell::Empty => true,
            _ => false,
        }
    }

    fn get_random_empty_cell(&self) -> (usize, usize) {
        loop {
            let row = rand::random_range(0..3);
            let col = rand::random_range(0..3);
            let pos = (row, col);

            if !self.is_cell_empty(&(row, col)) {
                continue;
            }

            return pos;
        }
    }
}

fn main() {
    let mut game = Game::new();
    game.print_board();

    let mut input = String::new();
    println!("\nEnter a position (0-2)(0-2):");

    std::io::stdin()
        .read_line(&mut input)
        .expect("Failed to read your input!");

    let input = validate_input(&input.trim());
    println!("");

    match input {
        Ok(value) => {
            if game.is_cell_empty(&value) {
                game.place(value, false);
                println!("You:");
                game.print_board();
            } else {
                println!("The cell is already taken.")
            }
        }
        Err(err) => println!("{}", err),
    }

    game.place(game.get_random_empty_cell(), true);

    println!("\nMachine:");
    game.print_board();
}

fn validate_input(input: &str) -> Result<(usize, usize), &str> {
    if input.chars().count() != 2 {
        return Err("Your input should be exactly 2 characters long!");
    }

    match input.parse::<usize>() {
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
