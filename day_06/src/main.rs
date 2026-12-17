use std::{cmp, collections::{HashSet, VecDeque}, fs::File, io::{BufRead, BufReader}, usize};

const MAX_LEN: usize = 10_000;

fn main() {
    let graph = BufReader::new(File::open("./resources/input.txt").unwrap())
        .lines()
        .map(|l| l.unwrap())
        .collect();

    let graph = parse_graph(graph);
    let res1 = find_center(&graph);

    println!("stage1: {res1}");
}

///returns a representation of the given graph as a vector of neighbours
///where the ithe entry is a vector containing all the neighbours of node i+1
fn parse_graph(literal: Vec<String>) -> Vec<HashSet<usize>> {
    let mut graph = vec![HashSet::new(); MAX_LEN];
    let mut max_node = 0;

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

        max_node = cmp::max(max_node, node);

        let neighbours: Vec<usize> = parts.get(1)
            .ok_or_else(|| format!("Invalid line {}", line))
            .and_then(|neighbours| -> Result<Vec<usize>, String> {
                neighbours.split(|c| c == ',')
                    .map(|lit| lit.parse().map_err(|_| format!("Invalid line {}", line)))
                    .collect()
            }).unwrap();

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
            .for_each(|&n| {
                max_node = cmp::max(max_node, n);

                match graph.get_mut(n - 1) {
                    Some(nth_neighbours) => { nth_neighbours.insert(node); },
                    None => graph.insert(n - 1, HashSet::from_iter(vec![node]))
                }
            }
        );

    }

    graph.into_iter().take(max_node).collect()
}

fn find_center(graph: &[HashSet<usize>]) -> usize {
    //we define the center as the node for which 
    //max(node.distance(other) for each other in graph \ node)
    //is the minimum
    //
    //to do so we run bfs on the graph for each node and map the node to each max distance
    //then we take the minimum of each values

    let total_nodes = graph.len();
    let mut max_distances: Vec<usize> = Vec::with_capacity(total_nodes);

    for node in 1..=total_nodes {
        max_distances.push(calculate_max_distance(&graph, node));
    }

    let mut min = usize::MAX;
    let mut max_node = 0;

    for node in 1..=total_nodes {
        let max_i = max_distances[node - 1];

        if max_i == 0 { continue; }     //skip

        if  max_i < min { 
            max_node = node;
            min = max_i;
        }
    }

    max_node
}

fn calculate_max_distance(graph: &[HashSet<usize>], node: usize) -> usize {
    let mut seen = vec![false; graph.len()];
    let mut max_dist = 0;

    let mut remaining = VecDeque::from([(node, 0)]);

    while let Some((next, distance)) = remaining.pop_front() {
        let neighbours = &graph[next - 1];

        max_dist = cmp::max(max_dist, distance);

        for n in neighbours {
            if !seen[n - 1] {
                seen[n - 1] = true;
                remaining.push_back((*n, distance + 1));
            }
        }
    }

    max_dist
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

    #[test]
    fn test_calculate_max_distance() {
        let graph = vec![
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

        assert_eq!(calculate_max_distance(&graph, 1), 3);
        assert_eq!(calculate_max_distance(&graph, 2), 4);
        assert_eq!(calculate_max_distance(&graph, 3), 4);
        assert_eq!(calculate_max_distance(&graph, 4), 4);
        assert_eq!(calculate_max_distance(&graph, 5), 3);
        assert_eq!(calculate_max_distance(&graph, 6), 2);
        assert_eq!(calculate_max_distance(&graph, 7), 4);
        assert_eq!(calculate_max_distance(&graph, 8), 3);
        assert_eq!(calculate_max_distance(&graph, 9), 3);
    }

    #[test]
    fn test_find_center() {
        let graph = vec![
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

        assert_eq!(find_center(&graph), 6);
    }
}
