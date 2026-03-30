use rand::RngExt;
use std::collections::BTreeSet;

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
    let mut table_col: Vec<i32> = vec![-1; nv as usize];
    let mut table_col2: Vec<i32> = vec![-1; nv as usize];
    greedy(&mut g, &mut table_col, nv as u32);
    for c in table_col.iter() {
        print!("{} ", *c);
    }
    println!();
    greedy_opt(&mut g, &mut table_col2, nv as u32);
    for c in table_col2.iter() {
        print!("{} ", *c);
    }
    println!();
}

fn greedyc(
    graph: &mut Graph,
    no_col: &BTreeSet<i32>,
    new_color: &mut BTreeSet<i32>,
    color: u32,
    table_col: &mut [i32],
) {
    new_color.clear();
    for q in no_col.iter() {
        let mut adj: bool = false;
        for w in new_color.iter() {
            if *graph.edge(*q, *w) == 1 {
                adj = true;
                break;
            }
        }
        if !adj {
            table_col[*q as usize] = color as i32;
            new_color.insert(*q);
        }
    }
}

fn greedy(graph: &mut Graph, table_col: &mut [i32], nv: u32) {
    let mut color: u32 = 0;
    let mut no_col: BTreeSet<i32> = (0..nv as i32).collect();
    let mut new_color: BTreeSet<i32> = BTreeSet::new();

    while !no_col.is_empty() {
        greedyc(graph, &no_col, &mut new_color, color, table_col);
        no_col = &no_col - &new_color;
        color += 1;
    }
}

fn greedy_opt(graph: &mut Graph, table_col: &mut [i32], nv: u32) {
    let mut forbidden_color = vec![false; nv as usize];

    for u in 0..nv as usize {
        for v in 0..nv as usize {
            if v != u && *graph.edge(u as i32, v as i32) == 1 && table_col[v] != -1 {
                forbidden_color[table_col[v] as usize] = true;
            }
        }
        for (c, t) in forbidden_color.iter().enumerate() {
            if !*t {
                table_col[u] = c as i32;
                break;
            }
        }
        forbidden_color.fill(false);
    }
}
