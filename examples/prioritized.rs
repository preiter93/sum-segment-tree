//! Prioritized experience replay usage: store transitions in a side buffer and
//! let the sum tree sample indices proportional to their priority.

use sum_segment_tree::SumTree;

fn main() {
    let mut tree = SumTree::new(4);
    let mut data: Vec<Option<&str>> = vec![None; tree.capacity()];

    for (label, priority) in [("a", 5.0), ("b", 1.0), ("c", 1.0), ("d", 3.0)] {
        let index = tree.push(priority);
        data[index] = Some(label);
    }

    println!("total = {}", tree.total());
    for s in [0.5, 5.5, 6.5, 8.0] {
        let (index, priority) = tree.get(s).unwrap();
        println!(
            "s={s:>4} -> index {index} = {:?} (priority {priority})",
            data[index]
        );
    }

    // Priorities change as the agent learns; update in place.
    tree.update(1, 10.0);
    println!("after update, total = {}", tree.total());
    let (index, _) = tree.get(6.0).unwrap();
    println!("s=6.0 now samples index {index} = {:?}", data[index]);
}
