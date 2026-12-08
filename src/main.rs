use std::thread;
use std::time::Duration;

// use minifb::{Key, Window, WindowOptions};

// const WIDTH: usize = 640;
// const HEIGHT: usize = 480;

#[derive(PartialEq, Eq)] //pour pouvoir faire board[i-1][j] == Cellule::Vivante
#[derive(Clone, Copy)] //pour pouvoir créer une copie de la matrice avec les enum
enum Cellule {
    Morte,
    Vivante,
}

fn create_board(n: usize) -> Vec<Vec<Cellule>> {
	vec![vec![Cellule::Morte; n]; n]
}

fn print_board(board: &Vec<Vec<Cellule>>) -> () {
    for line in board {
        for case in line {
            match case {
                Cellule::Vivante => print!("# "),
                Cellule::Morte => print!(". "),
            }
        }
        println!();
    }
    println!()
}

fn change_case(i:usize,j:usize,board: &Vec<Vec<Cellule>>)-> Cellule {
    let mut result = Cellule::Morte;
    let case:Cellule = board[i][j];
    if i==0 || j==0 || i ==board.len() || j== board.len() {
        return Cellule::Morte
    }
    else{
            let mut comptage=0;
            if board[i-1][j-1]==Cellule::Vivante {
                comptage+=1;
            }
            if board[i-1][j]==Cellule::Vivante {
                comptage+=1;
            }
            if board[i-1][j+1]==Cellule::Vivante {
                comptage+=1;
            }
            if board[i][j-1]==Cellule::Vivante {
                comptage+=1;
            }
            if board[i][j+1]==Cellule::Vivante {
                comptage+=1;
            }
            if board[i+1][j-1]==Cellule::Vivante {
                comptage+=1;
            }
            if board[i+1][j]==Cellule::Vivante {
                comptage+=1;
            }
            if board[i+1][j+1]==Cellule::Vivante {
                comptage+=1;
            }
            if comptage==3 && case==Cellule::Morte{
                result=Cellule::Vivante;
            }
            if case==Cellule::Vivante{
                if comptage==3 || comptage==2{
                    result = Cellule::Vivante;
                }
            }
        }
    return result
}

fn update(old: &Vec<Vec<Cellule>>, new: &mut Vec<Vec<Cellule>>) -> () {
    let n = old.len();
    for i in 0..n-1 {
        for j in 0..n-1 {
            new[i][j] = change_case(i,j,old);
        }
    }
}

fn play(board: &Vec<Vec<Cellule>>) -> () {
    let n = board.len();
    let mut old = board.clone();
    let mut new = create_board(n);
    while old != new {
        print_board(&old);
        thread::sleep(Duration::from_secs(1));
        update(&old, &mut new);
        old = new;
        new = create_board(n);
    }
    print_board(&old);
}

fn main() {
    let mut board = create_board(10);
    board[1][2] = Cellule::Vivante;
    board[2][2] = Cellule::Vivante;
    board[3][2] = Cellule::Vivante;
    
    play(&board);
}