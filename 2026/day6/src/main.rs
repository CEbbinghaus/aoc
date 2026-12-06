use itertools::Itertools;
use std::{
    collections::{BTreeMap, BTreeSet, HashSet, VecDeque},
    time::Instant,
};

fn read_arg_to_string() -> String {
    let file = std::env::args().nth(1).expect("no file given");
    println!("Reading file: {}", file);

    let mut contents = std::fs::read_to_string(file).expect("could not read file");
    contents.truncate(contents.trim_end_matches('\n').len());
    contents
}

// #[derive(Debug)]
// struct Light<'a> {
// 	id: &'a str,
// 	nodes: Vec<&'a Light<'a>>
// }

// impl Hash for Light {

// }

// impl Ord for Light {

// }

// impl<'a> From<&'a str> for Light<'a> {
// 	fn from(value: &'a str) -> Self {
//     	Self {
//      		id: value,
//        		nodes: Vec::new()
//      	}
// 	}
// }

fn parse_lines_to_map<'a>(lines: &[&'a str]) -> BTreeMap<&'a str, BTreeSet<&'a str>> {
    let mut map: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for line in lines {
        let parts = line.split('-').collect_vec();
        assert!(parts.len() == 2);
        let left = parts[0];
        for right in parts[1].split(',') {
            map.entry(left).or_default().insert(right);
            map.entry(right).or_default().insert(left);
        }
    }

    map
}

fn find_corners<'a>(map: &BTreeMap<&'a str, BTreeSet<&'a str>>) -> Vec<&'a str> {
    let corners = map
        .iter()
        .filter_map(|(k, v)| (v.len() == 2).then_some(*k))
        .collect_vec();
    assert!(corners.len() == 4);
    corners
}

fn find_edges<'a>(
    map: &BTreeMap<&'a str, BTreeSet<&'a str>>,
    corners: &Vec<&'a str>,
) -> BTreeMap<(&'a str, &'a str), Vec<&'a str>> {
    let first_corner = corners[0];
    let mut queue = VecDeque::from([(first_corner, vec![first_corner])]);
    let mut paths: BTreeMap<(&str, &str), Vec<&str>> = BTreeMap::new();

    while let Some((light, path)) = queue.pop_front() {
        if corners.contains(&light) && path.len() > 1 {
            let start_corner = path[0];
            let end_corner = light;

            let mut path = path;

            let mut missing = false;
            paths.entry((start_corner, end_corner)).or_insert_with(|| {
                missing = true;
                path.clone()
            });
            paths.entry((end_corner, start_corner)).or_insert_with(|| {
                missing = true;
                path.reverse();
                path
            });

            if missing {
                let connections = map.get(light).unwrap().iter().collect_vec();

                for &connection in connections {
                    queue.push_back((connection, vec![light, connection]));
                }
            }

            continue;
        }

        for &connection in map.get(light).unwrap() {
            if path.contains(&connection) {
                continue;
            }

            // Eliminate any
            if map.get(connection).unwrap().len() == 4 {
                continue;
            }

            let path = {
                let mut vec = Vec::with_capacity(path.len() + 1);
                vec.clone_from(&path);
                vec.push(connection);
                vec
            };

            queue.push_back((connection, path));
        }
    }

    assert!(paths.len() == 8);

    paths
}

fn solution1(lines: &[&str]) -> usize {
    let map = parse_lines_to_map(lines);

    let corners = find_corners(&map);

    let edges = find_edges(&map, &corners);

    let pairs = {
        if edges.contains_key(&(corners[0], corners[1])) {
            [(corners[0], corners[1]), (corners[2], corners[3])]
        } else {
            [(corners[0], corners[2]), (corners[1], corners[3])]
        }
    };

    let [from_point, to_point] = pairs.map(|(from, to)| {
        let path = &edges[&(from, to)];
        path[path.len() / 2]
    });

    let mut queue = VecDeque::from([(from_point, vec![from_point])]);
    let mut visited = HashSet::new();

    let halfway_path = 'search: {
        while let Some((light, path)) = queue.pop_front() {
            if !visited.insert(light) {
                // whoops, we have reached the same node
                // again through a different path. Oh well. lets skip
                continue;
            }

            if light == to_point {
                break 'search Some(path);
            }

            for &neighbour in &map[light] {
                if visited.contains(neighbour) {
                    continue;
                }

                let path = {
                    let mut vec = Vec::with_capacity(path.len() + 1);
                    vec.clone_from(&path);
                    vec.push(neighbour);
                    vec
                };
                queue.push_back((neighbour, path));
            }
        }
        None
    }
    .unwrap();

    assert!(halfway_path.len() % 2 == 1);

    halfway_path[halfway_path.len() / 2].parse().unwrap()
}

fn solution2(lines: &[&str]) -> (isize, isize) {
    let map = parse_lines_to_map(lines);
    let corners = find_corners(&map);
    let edges = find_edges(&map, &corners);

    let y_edge = {
        if edges.contains_key(&(corners[0], corners[1])) {
            (corners[0], corners[1])
        } else {
            (corners[0], corners[2])
        }
    };

    let mut coordinates = BTreeMap::new();

    let mut queue = VecDeque::from(
        edges[&y_edge]
            .iter()
            .enumerate()
            .map(|(y, &node)| (node, (0_isize, y as isize)))
            .collect_vec(),
    );
    let mut visited = BTreeSet::new();
    for node in &edges[&y_edge] {
        visited.insert(node);
    }

    while let Some((node, (x, y))) = queue.pop_front() {
        assert!(coordinates.insert(node, (x, y)).is_none());

        for neighbour in &map[node] {
            // this eliminates every y neighbour since BFS
            if visited.contains(neighbour) {
                continue;
            }

            // we insert it early to ensure that no node is queued twice
            visited.insert(neighbour);
            queue.push_back((neighbour, (x + 1, y)));
        }
    }

    assert!(map.iter().all(|(k, _)| coordinates.contains_key(k)));
    assert!(coordinates.values().duplicates().count() == 0);

    let transforms: [fn((isize, isize)) -> (isize, isize); 8] = [
        |(x, y)| (x, y),
        |(x, y)| (-x, y),
        |(x, y)| (x, -y),
        |(x, y)| (-x, -y),
        |(x, y)| (y, x),
        |(x, y)| (-y, x),
        |(x, y)| (y, -x),
        |(x, y)| (-y, -x),
    ];

    let node_1_coord = coordinates["1"];
    let node_1_coord_target = (47_isize, 30_isize);

    let node_2_coord = coordinates["2"];
    let node_2_coord_target = (29_isize, 59_isize);

    let node_3_coord = coordinates["3"];
    let node_3_coord_target = (56_isize, 35_isize);

    'test: {
        for transform in transforms {
            let node_1_coord = transform(node_1_coord);
            let (dx, dy) = (
                node_1_coord_target.0 - node_1_coord.0,
                node_1_coord_target.1 - node_1_coord.1,
            );

            let node_2_coord = transform(node_2_coord);
            let node_3_coord = transform(node_3_coord);
            if (node_2_coord.0 + dx, node_2_coord.1 + dy) == node_2_coord_target
                && (node_3_coord.0 + dx, node_3_coord.1 + dy) == node_3_coord_target
            {
                let target_node = transform(coordinates["2026"]);
                break 'test (target_node.0 + dx, target_node.1 + dy);
            }
        }
        panic!("Unable to find answer");
    }
}

fn main() {
    let contents = read_arg_to_string();

    let lines: Vec<_> = contents.lines().collect();

    let start = Instant::now();
    println!("Solution 1: {} in {:?}", solution1(&lines), start.elapsed());
    let start = Instant::now();
    println!(
        "Solution 2: {:?} in {:?}",
        solution2(&lines),
        start.elapsed()
    );
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_solution1() {
        let lines: Vec<_> = "some\n\
        input\n\
        goes\n\
        here"
            .lines()
            .collect();

        assert_eq!(solution1(&lines), 69);
    }

    #[test]
    fn test_solution2() {
        let lines: Vec<_> = "some\n\
        input\n\
        goes\n\
        here"
            .lines()
            .collect();

        assert_eq!(solution2(&lines), 42);
    }

    // #[test]
    // fn test_input() {
    //     let input: Vec<_> = include_str!("../input").lines().collect();

    //     assert!(solution1(&input) < 69420)
    // }
}
