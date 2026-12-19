#[derive(Debug)]
struct Node {
    left: usize,
    right: usize,
    up: usize,
    down: usize,
    column: usize,
    row_id: usize,
}

#[derive(Debug)]
struct Column {
    size: usize,
}

pub struct DLX {
    nodes: Vec<Node>,
    columns: Vec<Column>,
    head: usize,
    answer: Vec<usize>,
    // Each entry is (col, r): col is the covered column header, r is the
    // selected row node whose columns are currently covered.
    search_stack: Vec<(usize, usize)>,
    exhausted: bool,
}

impl DLX {
    pub fn new(
        rows: Vec<Vec<u8>>,
        secondary: Vec<usize>,
        clues: Vec<usize>,
    ) -> Self {
        let n_cols = rows[0].len();

        let mut is_secondary = vec![false; n_cols];

        for c in secondary {
            assert!(c < n_cols, "secondary column index out of range");
            assert!(!is_secondary[c], "duplicate secondary column");
            is_secondary[c] = true;
        }

        let mut columns = vec![
            Column {
                size: 0
            }
        ];

        for _ in 0..n_cols {
            columns.push(Column {
                size: 0,
            });
        }

        let mut nodes = Vec::with_capacity(n_cols + 1);

        for i in 0..=n_cols {
            nodes.push(Node {
                left: i,
                right: i,
                up: i,
                down: i,
                column: i,
                row_id: usize::MAX,
            });
        }

        // Link only primary columns into the root's horizontal list.
        let mut last = 0;

        for c in 1..=n_cols {
            if !is_secondary[c - 1] {
                nodes[last].right = c;
                nodes[c].left = last;
                last = c;
            }
        }

        nodes[last].right = 0;
        nodes[0].left = last;

        let mut row_nodes = vec![vec![]; rows.len()];

        for (r, row) in rows.iter().enumerate() {
            for (c, &v) in row.iter().enumerate() {
                if v == 1 {
                    let idx = nodes.len();

                    let up = nodes[c + 1].up;

                    nodes.push(Node {
                        left: idx,
                        right: idx,
                        up,
                        down: c + 1,
                        column: c + 1,
                        row_id: r,
                    });

                    nodes[up].down = idx;
                    nodes[c + 1].up = idx;

                    columns[c + 1].size += 1;

                    row_nodes[r].push(idx);
                }
            }
        }

        for row in row_nodes {
            let len = row.len();

            for i in 0..len {
                let cur = row[i];

                nodes[cur].left =
                    row[(i + len - 1) % len];

                nodes[cur].right =
                    row[(i + 1) % len];
            }
        }

        let mut dlx = Self {
            nodes,
            columns,
            head: 0,
            answer: vec![],
            search_stack: vec![],
            exhausted: false,
        };

        for clue in clues {
            dlx.apply_clue(clue);
        }

        dlx
    }

    fn apply_clue(&mut self, row_id: usize) {
        let row = self
            .nodes
            .iter()
            .position(|n| n.row_id == row_id)
            .expect("invalid clue");

        self.answer.push(row_id);

        self.cover(self.nodes[row].column);

        let mut j = self.nodes[row].right;

        while j != row {
            self.cover(self.nodes[j].column);
            j = self.nodes[j].right;
        }
    }

    fn cover(&mut self, col: usize) {
        let left = self.nodes[col].left;
        let right = self.nodes[col].right;

        self.nodes[left].right = right;
        self.nodes[right].left = left;

        let mut i = self.nodes[col].down;

        while i != col {
            let mut j = self.nodes[i].right;

            while j != i {
                let up = self.nodes[j].up;
                let down = self.nodes[j].down;

                self.nodes[up].down = down;
                self.nodes[down].up = up;

                self.columns[self.nodes[j].column].size -= 1;

                j = self.nodes[j].right;
            }

            i = self.nodes[i].down;
        }
    }

    fn uncover(&mut self, col: usize) {
        let mut i = self.nodes[col].up;

        while i != col {
            let mut j = self.nodes[i].left;

            while j != i {
                self.columns[self.nodes[j].column].size += 1;

                let up = self.nodes[j].up;
                let down = self.nodes[j].down;

                self.nodes[up].down = j;
                self.nodes[down].up = j;

                j = self.nodes[j].left;
            }

            i = self.nodes[i].up;
        }

        let left = self.nodes[col].left;
        let right = self.nodes[col].right;

        self.nodes[left].right = col;
        self.nodes[right].left = col;
    }

    fn search_next(&mut self) -> bool {
        // If the stack is non-empty we are resuming after a previously returned
        // solution, so we start in backtracking mode to advance past it.
        let mut backtracking = !self.search_stack.is_empty();

        loop {
            if backtracking {
                if let Some(&(col, r)) = self.search_stack.last() {
                    // Undo row r: uncover its columns right-to-left.
                    let mut j = self.nodes[r].left;
                    while j != r {
                        self.uncover(self.nodes[j].column);
                        j = self.nodes[j].left;
                    }
                    self.answer.pop();

                    let next_r = self.nodes[r].down;
                    if next_r != col {
                        // Try the next row at this level.
                        *self.search_stack.last_mut().unwrap() = (col, next_r);
                        self.answer.push(self.nodes[next_r].row_id);
                        let mut j = self.nodes[next_r].right;
                        while j != next_r {
                            self.cover(self.nodes[j].column);
                            j = self.nodes[j].right;
                        }
                        backtracking = false;
                    } else {
                        // Exhausted all rows for this column.
                        self.uncover(col);
                        self.search_stack.pop();
                    }
                } else {
                    return false;
                }
            } else {
                // Select the column with the fewest rows (MRV heuristic).
                let mut selected = None;
                let mut best = usize::MAX;
                let mut c = self.nodes[self.head].right;
                while c != self.head {
                    if self.columns[c].size < best {
                        best = self.columns[c].size;
                        selected = Some(c);
                    }
                    c = self.nodes[c].right;
                }

                match selected {
                    None => return true,
                    Some(col) => {
                        if self.columns[col].size == 0 {
                            backtracking = true;
                        } else {
                            self.cover(col);
                            let r = self.nodes[col].down;
                            self.search_stack.push((col, r));
                            self.answer.push(self.nodes[r].row_id);
                            let mut j = self.nodes[r].right;
                            while j != r {
                                self.cover(self.nodes[j].column);
                                j = self.nodes[j].right;
                            }
                        }
                    }
                }
            }
        }
    }

    pub fn solve(&mut self) -> Option<Vec<usize>> {
        if self.exhausted {
            return None;
        }
        if self.search_next() {
            Some(self.answer.clone())
        } else {
            self.exhausted = true;
            None
        }
    }
}