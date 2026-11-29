use arbitru_core::draughts::Draughts;
use arbitru_core::trick::MiniTrick;
use arbitru_core::{Game, Outcome, TicTacToe, count_outcomes, perft, play_random};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["--version"] => println!("arbitru {}", env!("CARGO_PKG_VERSION")),
        ["games"] => println!("tictactoe trick draughts"),
        // Backwards compatible forms: the default game is tic-tac-toe.
        ["perft", d] => run("tictactoe", "perft", Some(d)),
        ["outcomes"] => run("tictactoe", "outcomes", None),
        ["--game", game, cmd] => run(game, cmd, None),
        ["--game", game, cmd, arg] => run(game, cmd, Some(arg)),
        _ => usage(),
    }
}

fn run(game: &str, cmd: &str, arg: Option<&str>) {
    match game {
        "tictactoe" => dispatch(TicTacToe::new(), cmd, arg, |m| m.to_string()),
        "trick" => dispatch(MiniTrick::demo(), cmd, arg, |m| m.to_string()),
        "draughts" => dispatch(Draughts::new(), cmd, arg, |m| m.notation()),
        _ => usage(),
    }
}

fn dispatch<G: Game>(g: G, cmd: &str, arg: Option<&str>, show: impl Fn(&G::Move) -> String) {
    let num = arg.and_then(|a| a.parse::<u64>().ok());
    match (cmd, num) {
        ("perft", Some(d)) => println!("{}", perft(&g, d as u32)),
        ("outcomes", None) => {
            let (a, b, c) = count_outcomes(&g);
            println!("first wins {a}, second wins {b}, draws {c}");
        }
        // Random playout with a seed: prints the moves and the result.
        ("play", Some(seed)) => {
            let (end, line) = play_random(g, seed, 1000);
            let moves: Vec<String> = line.iter().map(&show).collect();
            println!("{}", moves.join(" "));
            match end.outcome() {
                Some(Outcome::Win(p)) => println!("winner: {p:?} after {} plies", line.len()),
                Some(Outcome::Draw) => println!("draw after {} plies", line.len()),
                None => println!("unfinished after {} plies", line.len()),
            }
        }
        _ => usage(),
    }
}

fn usage() {
    eprintln!(
        "usage: arbitru [--game tictactoe|trick|draughts] perft DEPTH | outcomes | play SEED"
    );
    eprintln!("       arbitru games | --version");
    std::process::exit(2);
}
