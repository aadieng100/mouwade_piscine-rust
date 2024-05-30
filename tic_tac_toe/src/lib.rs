// pub fn tic_tac_toe(table: Vec<Vec<&str>>) -> String {
//     if horizontal("O", &table) || vertical("O", &table) || diagonals("O", &table) {
//         return "player O won".to_string();
//     }
//     if horizontal("X", &table) || vertical("X", &table) || diagonals("X", &table) {
//         return "player X won".to_string();
//     }
//     "tie".to_string()
// }
// 
// pub fn diagonals(player: &str, table: &Vec<Vec<&str>>) -> bool {
//     let mut result: bool = false;
//     let mut player_check_diag1: Vec<bool> = Vec::new();
//     let mut player_check_diag2: Vec<bool> = Vec::new();

//     for i in 0..table.len() {
//         if table[i][table.len() - i - 1] == player {
//             player_check_diag1.push(true);
//         }
//         if table[i][i] == player {
//             player_check_diag2.push(true)
//         }
//         if player_check_diag1.len() == 3 || player_check_diag2.len() == 3 {
//             result = true;
//             break;
//         }
//     }
//     result
// }
// 
// pub fn horizontal(player: &str, table: &Vec<Vec<&str>>) -> bool {
//     let mut player_check: Vec<bool> = Vec::new();
//     let mut result: bool = false;
//     for i in 0..table.len() {
//         for j in 0..table[i].len() {
//             if table[i][j].contains(&player.to_string()) {
//                 player_check.push(true);
//             }
//         }
//         if player_check.len() == 3 {
//             result = true;
//             break;
//         }
//         player_check.clear();
//     }
//     result
// }
// 
// pub fn vertical(player: &str, table: &Vec<Vec<&str>>) -> bool {
//     let mut player_check: Vec<bool> = Vec::new();
//     let mut result: bool = false;
//     for i in 0..table.len() {
//         for j in 0..table[0].len() {
//             if table[j][i].contains(&player.to_string()) {
//                 player_check.push(true);
//             }
//         }
//         if player_check.len() == 3 {
//             result = true;
//             break;
//         }
//         player_check.clear();
//     }
//     result
// }

pub fn tic_tac_toe(table: Vec<Vec<&str>>) -> String {
    if horizontal("O", &table) || vertical("O", &table) || diagonals("O", &table) {
        return "player O won".to_string();
    }
    if horizontal("X", &table) || vertical("X", &table) || diagonals("X", &table) {
        return "player X won".to_string();
    }
    return "tie".to_string();
}
pub fn diagonals(player: &str, table: &Vec<Vec<&str>>) -> bool {
    let n = table.len();
    let mut diag1 = true;
    let mut diag2 = true;
    
    for i in 0..n {
        if table[i][i] != player {
            diag1 = false;
        }
        if table[i][n - 1 - i] != player {
            diag2 = false;
        }
    }
    
    diag1 || diag2
}
pub fn horizontal(player: &str, table: &Vec<Vec<&str>>) -> bool {
    for row in table.iter() {
        if row.iter().all(|&cell| cell == player) {
            return true;
        }
    }
    false
}
pub fn vertical(player: &str, table: &Vec<Vec<&str>>) -> bool {
    let n = table.len();
    
    for col in 0..n {
        let mut all_match = true;
        for row in 0..n {
            if table[row][col] != player {
                all_match = false;
                break;
            }
        }
        if all_match {
            return true;
        }
    }
    false
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let dig = vec![
            vec!["O", "O", "X"],
            vec!["O", "X", "O"],
            vec!["X", "#", "X4"],
        ];
        let result = tic_tac_toe(dig);
        assert_eq!(result, "PlayerX won");
    }
}
