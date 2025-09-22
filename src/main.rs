use macroquad::prelude::*;
use smallrand::SmallRng;

const LINE_SIZE: usize = 704;
const RECT_SIZE: f32 = 2.0;
const MAX_ITERS: usize = 360;

#[derive(Clone, Copy)]
pub struct Line {
    cells: [bool; LINE_SIZE],
}

impl Line {
    pub fn random() -> Self {
        let mut rng = SmallRng::new();

        let mut cells = [false; LINE_SIZE];

        for i in 0..LINE_SIZE {
            cells[i] = rng.random();
        }

        Self { cells }
    }

    pub fn next(&self, rule_set: &RuleSet) -> Self {

        let mut cells = [false; LINE_SIZE];

        cells[0] = rule_set.result([false, self.cells[0], self.cells[1]]);
        cells[LINE_SIZE-1] = rule_set.result([
                self.cells[LINE_SIZE-2], 
                self.cells[LINE_SIZE-1], 
                false,
        ]);

        for i in 1..(LINE_SIZE-1) {
            cells[i] = rule_set.result([
                self.cells[i-1],
                self.cells[i],
                self.cells[i+1],
            ])
        }

        Self { cells }

    }
}

#[derive(Debug)]
pub struct RuleSet {
    results: [bool; 8], 
}

impl RuleSet {
    pub fn random() -> Self {
        let mut rng = SmallRng::new();

        let mut results = [false; 8];

        for i in 0..8 {
            results[i] = rng.random();
        }

        Self { results }
    }

    pub fn result(&self, key: [bool; 3]) -> bool {
        let mut i = 0_usize;

        for j in 0..3 {
            if key[j] == true {
                i += 1 << j;
            }
        }

        self.results[i]

    }
}

#[macroquad::main("main")]
async fn main() {

    let mut current_line = Line::random();
    let rule_set = RuleSet::random();

    let mut lines = Vec::new();

    let mut count = 0;


    println!("{rule_set:#?}");

    loop {

        lines.push(current_line);

        current_line = current_line.next(&rule_set);

        

        clear_background(BLACK);

        for (i, line) in lines.iter().enumerate() {

            for (j, cell) in line.cells.iter().enumerate() {

                let color = if cell == &true { WHITE } else { BLACK };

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
                if is_key_pressed(KeyCode::Space) { break; }
            }
        }

        next_frame().await
    }


}
