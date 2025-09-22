use macroquad::prelude::*;
use smallrand::SmallRng;

const LINE_SIZE: usize = 200;
const RECT_SIZE: f32 = 5.0;
const MAX_ITERS: usize = 300;

pub fn random_f32(rng: &mut SmallRng) -> f32 {
    let int_num: u16 = rng.random();
    let max = std::u16::MAX as f32;
    (2.0*int_num as f32)/max - 1.0
}

pub fn sigmoid(x: f32) -> f32 {
    // let e = 2.71_f32;

    // let e_p_x = e.powf(x);
    // let e_n_x = e.powf(-x);

    // (e_p_x - e_n_x)/(2.0*(e_p_x + e_n_x)) + 0.5

    if x > 1.0 { 1.0 } else if x < -1.0 { 0.0 } else { x/2.0 + 0.5 }

}

#[derive(Clone, Copy)]
pub struct Cell(f32, f32);

impl Cell {
    pub fn random_pos(rng: &mut SmallRng) -> Self {
        let a = random_f32(rng)*0.5 + 0.5;
        let b = random_f32(rng)*0.5 + 0.5;

        Self(a, b)
    }

    // pub fn random(rng: &mut SmallRng) -> Self {
    //     let a = random_f32(rng);
    //     let b = random_f32(rng);

    //     Self(a, b)
    // }    

}

#[derive(Clone, Copy)]
pub struct Line {
    cells: [Cell; LINE_SIZE],
}

impl Line {
    pub fn random() -> Self {
        let mut rng = SmallRng::new();

        let mut cells = [Cell(0.0, 0.0); LINE_SIZE];

        for i in 0..LINE_SIZE {
            cells[i] = Cell::random_pos(&mut rng);
        }

        Self { cells }
    }

    pub fn next(&self, rule_set: &RuleSet) -> Self {

        let mut cells = [Cell(0.0, 0.0); LINE_SIZE];

        cells[0] = rule_set.result([
            Cell(0.0, 0.0), 
            Cell(0.0, 0.0), 
            self.cells[0], 
            self.cells[1], 
            self.cells[2]
        ]);
        cells[1] = rule_set.result([
            Cell(0.0, 0.0), self.cells[0], self.cells[1], self.cells[2], self.cells[3]
        ]);        
        cells[LINE_SIZE-2] = rule_set.result([
                self.cells[LINE_SIZE-4], 
                self.cells[LINE_SIZE-3], 
                self.cells[LINE_SIZE-2], 
                self.cells[LINE_SIZE-1], 
                Cell(0.0, 0.0),
        ]);
        cells[LINE_SIZE-1] = rule_set.result([
                self.cells[LINE_SIZE-3], 
                self.cells[LINE_SIZE-2], 
                self.cells[LINE_SIZE-1], 
                Cell(0.0, 0.0),
                Cell(0.0, 0.0),
        ]);

        for i in 2..(LINE_SIZE-2) {
            cells[i] = rule_set.result([
                self.cells[i-2],
                self.cells[i-1],
                self.cells[i],
                self.cells[i+1],
                self.cells[i+2],
            ])
        }

        Self { cells }

    }
}

#[derive(Debug)]
pub struct RuleSet {
    weights: [f32; 5],
    bias: f32,
}

impl RuleSet {
    pub fn random() -> Self {
        let mut rng = SmallRng::new();

        let mut weights = [0.0; 5];
        
        for i in 0..5 {
            weights[i] = random_f32(&mut rng);
        }

        let bias = random_f32(&mut rng)/2.0 - 0.5;

        Self { weights, bias }
    }

    pub fn result(&self, key: [Cell; 5]) -> Cell {

        let first = {
            let b = self.bias;

            let mut a = 0.0;

            for j in 0..5 {
                a += self.weights[j]*key[j].0;
            }

            a += b;

            sigmoid(a)
        };

        let second = {
            let b = self.bias;

            let mut a = 0.0;

            for j in 0..5 {
                a += self.weights[j]*key[j].1;
            }

            a += b;

            sigmoid(a)
        };

        Cell(first, second)

    }

    pub fn update(&mut self) {
        let mut rng = SmallRng::new();

        for j in 0..5 {
            self.weights[j] += random_f32(&mut rng)/10.0;
        }

        // self.bias += random_f32(&mut rng)/10.0;

    }
}

#[macroquad::main("main")]
async fn main() {

    let mut current_line = Line::random();

    // let mut cells = [Cell(0.0, 0.0); LINE_SIZE];

    // cells[LINE_SIZE/4] = Cell(1.0, 0.0);
    // cells[3*LINE_SIZE/4] = Cell(0.0, 1.0);

    // let mut current_line = Line { cells };

    let mut rule_set = RuleSet::random();

    // let mut rule_set = RuleSet {
    //     weights: [-1.0, 1.0, 0.1, -1.0, -1.9], 
    //     bias: -0.5,
    // };

    let mut lines = Vec::new();

    let mut count = 0;

    println!("{rule_set:#?}");

    'outer: loop {

        lines.push(current_line);

        current_line = current_line.next(&rule_set);

        rule_set.update();

        clear_background(BLACK);

        for (i, line) in lines.iter().enumerate() {

            for (j, cell) in line.cells.iter().enumerate() {

                let color = Color::new(cell.1*0.3, 0.0, cell.1*0.5+cell.0*0.4, 1.0);

                draw_rectangle(
                    j as f32 * RECT_SIZE,
                    i as f32 * RECT_SIZE, 
                    RECT_SIZE, 
                    RECT_SIZE, 
                    color,
                );

            }

        }


        count += 1;

        if count > MAX_ITERS {
            loop {
                if is_key_pressed(KeyCode::Space) { break 'outer; }
            }
        }

        next_frame().await
    }


}
