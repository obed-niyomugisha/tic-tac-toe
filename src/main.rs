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
