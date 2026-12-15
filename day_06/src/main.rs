use std::collections::HashSet;

const MAX_LEN: usize = 10_000;

fn main() {
    println!("Hello, world!");
}

///returns a representation of the given graph as a vector of neighbours
///where the ithe entry is a vector containing all the neighbours of node i+1
fn parse_graph(literal: Vec<String>) -> Vec<HashSet<usize>> {
    let mut graph = vec![HashSet::new(); MAX_LEN];
    // <node>-<comma separated neighbours>
    for line in literal {
        let parts: Vec<String> = line.split(|c| c == '-')
            .map(|part| part.into())
            .collect();
        
        assert_eq!(parts.len(), 2);

        let node: usize = parts.get(0)
            .ok_or_else(|| format!("Invalid line {}", line))
            .and_then(|lit| lit.parse().map_err(|_| format!("Invalid line {}", line)))
            .unwrap();

        let neighbours: Vec<usize> = parts.get(1)
            .ok_or_else(|| format!("Invalid line {}", line))
            .and_then(|neighbours| -> Result<Vec<usize>, String> {
                neighbours.split(|c| c == ',')
                    .map(|lit| lit.parse().map_err(|_| format!("Invalid line {}", line)))
                    .collect()
            }).unwrap();

        dbg!(line);
        dbg!(node);
        dbg!(&neighbours);
        
        match graph.get_mut(node - 1) {
            Some(nth_neighbours) => { 
                neighbours.iter().for_each(|n| { nth_neighbours.insert(*n); });
            }, 
            None => {
                let mut neighbours_hs = HashSet::new();
                neighbours.iter().for_each(|n| { neighbours_hs.insert(*n); });
                graph.insert(node - 1, neighbours_hs);
            }
        }
        // let mut neighbours_hs = HashSet::new();
        // neighbours.iter().for_each(|n| { neighbours_hs.insert(*n); });
        // graph.insert(node - 1, neighbours_hs);

        neighbours.iter()
            .for_each(|n| 
                match graph.get_mut(n - 1) {
                    Some(nth_neighbours) => { nth_neighbours.insert(node); },
                    None => graph.insert(n - 1, HashSet::from_iter(vec![node]))
                }
            
        );

        dbg!(&graph[node - 1]);
        neighbours.iter().for_each(|n| { dbg!(&graph[dbg!(n) - 1]); });

    }

    graph.into_iter().filter(|hs| !hs.is_empty()).collect()
}

#[cfg(test)]
mod test {

    use super::*;
    use std::collections::HashSet;

    #[test]
    fn test_parse_graph() {
        let literal: Vec<String> = "7-8
            6-9,8
            1-4,6
            5-7,6,2
            9-2,4
            3-1
            8-3".lines()
            .map(|l| l.trim())
            .map(|l| l.into())
            .collect();
        /*
         * 4--9--2
         * |  |  |
         * 1--6--5
         * |  |  |
         * 3--8--7
        */

        let target_graph = vec![
           HashSet::from_iter(vec![3, 4, 6]),
           HashSet::from_iter(vec![5,9]),
           HashSet::from_iter(vec![1, 8]),
           HashSet::from_iter(vec![1, 9]),
           HashSet::from_iter(vec![2, 6, 7]),
           HashSet::from_iter(vec![1, 5, 8, 9]),
           HashSet::from_iter(vec![5, 8]),
           HashSet::from_iter(vec![3, 6, 7]),
           HashSet::from_iter(vec![2, 4, 6]),
        ];

        assert_eq!(parse_graph(literal), target_graph);
    }
}
