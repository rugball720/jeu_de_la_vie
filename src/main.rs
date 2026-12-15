mod gui;
use gui::*;

use minifb::{Key, Window, WindowOptions};

use std::thread;
use std::time::Duration;

const WIDTH: usize = 1500;
const HEIGHT: usize = 900;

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

fn update_board(old: &Vec<Vec<Cellule>>, new: &mut Vec<Vec<Cellule>>) -> () {
    let n = old.len();
    for i in 0..n-1 {
        for j in 0..n-1 {
            new[i][j] = change_case(i,j,old);
        }
    }
}

fn update_buffer(buffer : &mut [u32], board : &Vec<Vec<Cellule>>){
    let n = board.len();
    let cell_size = WIDTH / n;

    for i in 0..n-1 {
        for j in 0..n-1 {
            match board[i][j] {
                Cellule::Morte => rectangle(buffer, i * cell_size, j * cell_size, cell_size, cell_size, 0x00102040),
                Cellule::Vivante => rectangle(buffer, i * cell_size, j * cell_size, cell_size, cell_size, 0),
            }
        }
    }
}

fn play(board: &Vec<Vec<Cellule>>) -> () {
    let n = board.len();
    let mut old = board.clone();
    let mut new = create_board(n);

    let mut buffer: Vec<u32> = vec![0x00102040; WIDTH * HEIGHT];

    let options = WindowOptions {
        resize: true,           // fenêtre redimensionnable
        ..WindowOptions::default()
    };

    let mut window = Window::new(
        "Board",
        WIDTH,
        HEIGHT,
        options,
    )
    .expect("Impossible de créer la fenêtre");

    window.set_target_fps(60);

    window
        .update_with_buffer(&buffer, WIDTH, HEIGHT)
        .unwrap();

    while window.is_open() && !window.is_key_down(Key::Escape){
        update_board(&old, &mut new);
        old = new;
        new = create_board(n);

        update_buffer(&mut buffer, &old);

        window.update_with_buffer(&buffer, WIDTH, HEIGHT).unwrap();

        thread::sleep(Duration::from_millis(100));
    }
}

fn main() {
    let mut board = create_board(150);
    board[10][11] = Cellule::Vivante;
    board[11][12] = Cellule::Vivante;
    board[12][10] = Cellule::Vivante;
    board[12][11] = Cellule::Vivante;
    board[12][12] = Cellule::Vivante;
    
    play(&board);
}