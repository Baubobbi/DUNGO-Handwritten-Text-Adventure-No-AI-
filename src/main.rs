use std::io::{self, Write};
//use std::thread;

const WCHAR: &str = "\x1b[32m·\x1b[37m";
const WWIDTH: i32 = 50;
const WHEIGHT: i32 = 20;

const PLR_CHAR: &str = "\x1b[97m&\x1b[37m";
const NPC_CHAR: &str = "{Effect.BLINK}𖠋{Effect.BLINK}";

static mut PlrX: i32 = 3;
static mut PlrY: i32 = 3;


fn DrawMap() { 
    for y in 0..WHEIGHT {
        for x in 0..WWIDTH {
            let mut _CurrChar = "";
            
            unsafe {
                if PlrX == x && PlrY == y {
                    _CurrChar = PLR_CHAR;
			    } else {
                    _CurrChar = WCHAR;
		        }
            }
            print!("{}", _CurrChar);
        }
        // trennt alles was noch kommt von der map
        println!("");
    }
}

fn PlrNextMove(direct: &str) {
    unsafe {
        //println!("{}", direct);
        
        match direct {
            "up" => {PlrY -= 1},
            "down" => {PlrY += 1},
            "left" => {PlrX -= 1},
            "right" => {PlrX += 1},
            _ => (),
        }
    }
}

fn PrintStrNOW(msg: &str) {
    print!("{}", msg);
    io::stdout().flush().unwrap();
}

fn main() {
    
    loop {
        println!("  \x1b#3\x1b[102mD\x1b[100mU\x1b[102mN\x1b[100mG\x1b[102mO\x1b[0m\n----------");
    
        println!("\nType Start!: ");

        let mut startans = String::new();

        io::stdin().read_line(&mut startans).expect("!type Start to start!");
        
        if &mut startans.trim().to_lowercase() == "start" {
            break;
        }
    }
    
    loop {

        print!("\x1B[2J \x1B[H");

        for y in 0..WHEIGHT {
            for x in 0..WWIDTH {
                let mut _CurrChar = "";
                
                unsafe {

                    if PlrX == x && PlrY == y {
                        _CurrChar = PLR_CHAR;
                    } else {
                        _CurrChar = WCHAR;
                    }
                
                }

                print!("{}", _CurrChar);
            }

            println!("");
        }
        
        PrintStrNOW("What Move Next?: ");
	
        let mut ans = String::new();
        
        io::stdin().read_line(&mut ans).expect("ups...");
        
        PlrNextMove(&ans.trim());
    }
}
