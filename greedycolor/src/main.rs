use rand::RngExt;
use std::collections::HashSet;

struct Graph {
    g: Vec<u32>,
}

impl Graph {
    pub fn new(n: i32) -> Self {
        Graph {
            g: vec![0; (n * (n - 1) / 2) as usize],
        }
    }
    pub fn edge(&mut self, i: i32, j: i32) -> &mut u32 {
        let (a, b) = if i >= j { (i, j) } else { (j, i) };

        // Fórmula segura para índices que empiezan en 0
        let idx = (a * (a - 1) / 2 + b) as usize;

        &mut self.g[idx]
    }
}

fn main() {
    let nv: i32 = 4;
    let mut rng = rand::rng();
    let mut g: Graph = Graph::new(nv);
    rng.fill(&mut g.g[..]);
    g.g.iter_mut().for_each(|edge| {
        let bit: bool = rng.random();
        *edge = bit as u32;
    });
    for i in 0..nv {
        for j in i + 1..nv {
            // let bit: u32 = rng.random_range(0..=1);
            // *g.edge(i, j) = bit;
            print!("({},{})={}", i, j, *g.edge(i, j));
        }
        println!();
    }
    // println!("Hello, world!{}", "test");
}

fn greedyc(
    graph: &mut Graph,
    no_col: &HashSet<i32>,
    new_color: &mut HashSet<i32>,
    color: u32,
    table_col: &mut [u32],
) {
    new_color.clear();
    for q in no_col {
        let mut adj: bool = false;

        for w in new_color.iter() {
            if *graph.edge(*q, *w) == 1 {
                adj = true;
                break;
            }
        }
        if adj {
            table_col[*q as usize] = color;
            new_color.insert(*q);
        }
    }
}

fn greedy(graph: &mut Graph, table_col: &mut [u32], nv: u32) {
    let mut color: u32 = 0;
    let mut no_col: HashSet<i32> = (0..nv as i32).collect();
    let mut new_color: HashSet<i32> = HashSet::new();

    while !no_col.is_empty() {
        greedyc(graph, &no_col, &mut new_color, color, table_col);
        for q in new_color.iter() {
            no_col.remove(q);
        }
        color += 1;
    }
}
