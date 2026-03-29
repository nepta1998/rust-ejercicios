struct Graph {
    nv: i32,
    g: Vec<u32>,
}

impl Graph {
    pub fn new(n: i32) -> Self {
        Graph {
            nv: n,
            g: vec![0; (n * (n - 1) / 2) as usize],
        }
    }
    pub fn edge(&mut self, i: i32, j: i32) -> &mut u32 {
        let (a, b) = if i >= j { (i, j) } else { (j, i) };

        // Fórmula segura para índices que empiezan en 0
        let idx = (a * (a + 1) / 2 + b) as usize;

        &mut self.g[idx]
    }
}

fn main() {
    // let mut g: Graph = Graph::new(5);
    println!("Hello, world!");
}
