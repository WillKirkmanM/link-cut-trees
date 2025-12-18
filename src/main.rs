/// A node in the Link-Cut Tree.
#[derive(Clone, Default, Debug)]
struct Node {
    /// Children indices: [left, right]
    ch: [usize; 2],
    /// Parent index
    p: usize,
    /// Value of the node
    val: i32,
    /// Aggregate value of the subtree (in the Splay/Auxiliary tree sense)
    sum: i32,
    /// Lazy flag for path reversal
    rev: bool,
}

pub struct LinkCutTree {
    /// The arena storing all nodes. Index 0 is reserved as a "null" node.
    nodes: Vec<Node>,
}

impl LinkCutTree {
    /// Create a new Link-Cut Tree with `n` nodes (1-indexed).
    /// Initial values are 0.
    pub fn new(n: usize) -> Self {
        // We allocate n + 1 nodes. Index 0 is the dummy null node.
        let nodes = vec![Node::default(); n + 1];
        
        // Initialise nodes (optional, default is 0)
        // You could pass initial values here if needed.
        
        Self { nodes }
    }

    // --- Internal Splay Tree Operations ---

    /// Checks if node `x` is the root of its auxiliary Splay Tree.
    /// It is a root if its parent does not point back to it as a left or right child.
    fn is_root(&self, x: usize) -> bool {
        let p = self.nodes[x].p;
        // Node 0 is never a root in the meaningful sense, but technically p[0] is 0.
        // For x != 0:
        p == 0 || (self.nodes[p].ch[0] != x && self.nodes[p].ch[1] != x)
    }

    /// Recalculates aggregate values (e.g., sum, xor) for node `x`
    /// based on its children.
    fn push_up(&mut self, x: usize) {
        if x == 0 { return; }
        let l = self.nodes[x].ch[0];
        let r = self.nodes[x].ch[1];
        // XOR Sum example:
        self.nodes[x].sum = self.nodes[x].val ^ self.nodes[l].sum ^ self.nodes[r].sum;
    }

    /// Pushes lazy flags (reversal) down to children.
    fn push_down(&mut self, x: usize) {
        if x == 0 || !self.nodes[x].rev { return; }
        
        let l = self.nodes[x].ch[0];
        let r = self.nodes[x].ch[1];

        // Apply reversal to children
        if l != 0 { self.reverse(l); }
        if r != 0 { self.reverse(r); }

        // Clear flag
        self.nodes[x].rev = false;
    }

    /// Helper to apply reversal to a node.
    fn reverse(&mut self, x: usize) {
        self.nodes[x].rev = !self.nodes[x].rev;
        self.nodes[x].ch.swap(0, 1);
    }

    /// Rotates node `x` up.
    fn rotate(&mut self, x: usize) {
        let y = self.nodes[x].p;
        let z = self.nodes[y].p;
        
        // Determine if x is left (0) or right (1) child of y
        let k = if self.nodes[y].ch[1] == x { 1 } else { 0 };
        
        // Link x's child to y
        let w = self.nodes[x].ch[k ^ 1];
        if !self.is_root(y) {
            if self.nodes[z].ch[1] == y { self.nodes[z].ch[1] = x; }
            else { self.nodes[z].ch[0] = x; }
        }
        
        self.nodes[y].ch[k] = w;
        if w != 0 { self.nodes[w].p = y; }
        
        self.nodes[x].ch[k ^ 1] = y;
        self.nodes[y].p = x;
        self.nodes[x].p = z;

        self.push_up(y);
        self.push_up(x);
    }

    /// Splays node `x` to the root of its auxiliary tree.
    fn splay(&mut self, x: usize) {
        // 1. Push down all lazy tags from the root of the splay tree down to x.
        // We need a stack to do this top-down.
        let mut path = Vec::new();
        let mut curr = x;
        path.push(curr);
        while !self.is_root(curr) {
            curr = self.nodes[curr].p;
            path.push(curr);
        }
        while let Some(node) = path.pop() {
            self.push_down(node);
        }

        // 2. Perform rotations
        while !self.is_root(x) {
            let y = self.nodes[x].p;
            let z = self.nodes[y].p;
            
            if !self.is_root(y) {
                // Zig-Zig or Zig-Zag
                if (self.nodes[y].ch[1] == x) ^ (self.nodes[z].ch[1] == y) {
                    self.rotate(x); // Zig-Zag
                } else {
                    self.rotate(y); // Zig-Zig
                }
            }
            self.rotate(x);
        }
    }

    // --- Link-Cut Tree Operations ---

    /// Creates a solid path from the actual tree root to `x`.
    /// After access(x), x is the root of its aux tree and has no right child.
    pub fn access(&mut self, x: usize) {
        let mut t = 0;
        let mut u = x;
        while u != 0 {
            self.splay(u);
            self.nodes[u].ch[1] = t;
            self.push_up(u);
            t = u;
            u = self.nodes[u].p;
        }
    }

    /// Makes `x` the new root of the Link-Cut Tree.
    pub fn make_root(&mut self, x: usize) {
        self.access(x);
        self.splay(x);
        self.reverse(x);
    }

    /// Finds the root of the tree containing `x`.
    pub fn find_root(&mut self, mut x: usize) -> usize {
        self.access(x);
        self.splay(x);
        while self.nodes[x].ch[0] != 0 {
            x = self.nodes[x].ch[0];
            self.push_down(x);
        }
        self.splay(x); // Splay the root to make future accesses faster
        x
    }

    /// Adds an edge between `x` and `y`.
    /// Panics or fails if they are already connected (cycle).
    pub fn link(&mut self, x: usize, y: usize) {
        if self.find_root(x) == self.find_root(y) {
            return; // Already connected
        }
        self.make_root(x);
        self.nodes[x].p = y;
    }

    /// Removes the edge between `x` and `y`.
    pub fn cut(&mut self, x: usize, y: usize) {
        self.make_root(x);
        if self.find_root(y) != x || self.nodes[y].p != x || self.nodes[y].ch[0] != 0 {
            // Edge does not exist or structure is invalid
            return; 
        }
        self.nodes[y].p = 0;
        self.nodes[x].ch[1] = 0;
        self.push_up(x);
    }

    /// Updates the value of node `x`.
    pub fn set_value(&mut self, x: usize, val: i32) {
        self.splay(x); // Bring to top of aux tree
        self.nodes[x].val = val;
        self.push_up(x);
    }

    /// Queries the aggregate (XOR sum) on the path between `x` and `y`.
    pub fn query_path(&mut self, x: usize, y: usize) -> i32 {
        self.make_root(x);
        self.access(y);
        self.splay(y);
        self.nodes[y].sum
    }
}

// --- Usage Example ---
fn main() {
    // Create a forest with 5 nodes
    let mut lct = LinkCutTree::new(5);

    // Set values: Node i has value i
    for i in 1..=5 {
        lct.set_value(i, i as i32);
    }

    // Link: 1-2, 2-3, 4-5
    lct.link(1, 2);
    lct.link(2, 3);
    lct.link(4, 5);

    // Query Path 1-3: Should be 1 ^ 2 ^ 3 = 0
    println!("Path 1-3 XOR: {}", lct.query_path(1, 3)); 

    // Link components: 3-4
    lct.link(3, 4);
    
    // Tree is now 1-2-3-4-5
    // Query Path 1-5: 1^2^3^4^5 = 0^4^5 = 1
    println!("Path 1-5 XOR: {}", lct.query_path(1, 5));

    // Cut edge 2-3
    lct.cut(2, 3);
    
    // Now we have two trees: 1-2 and 3-4-5
    // Query Path 3-5: 3^4^5 = 2
    println!("Path 3-5 XOR: {}", lct.query_path(3, 5));
}