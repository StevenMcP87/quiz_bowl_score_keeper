use std::io::{self, Write};
use regex::Regex;
use std::fs::{self, File};
use std::path::Path;
use dirs::home_dir;
use opener::open;

use scanner_rust::ScannerAscii;

#[derive(Clone)]
#[derive(PartialEq)]
enum Operation {
    Score(String, i32),
    Round,
}

fn main() {
    let mut team_keys = Vec::new();
    let mut team_names = Vec::new();
    let mut scores = Vec::new();
    let mut score_table = Vec::new();
    let mut round = 1;
    let num_teams =
    loop
    {
        print!("Enter # of Teams (2-10 teams): ");
        io::stdout().flush().unwrap();
        let mut sc = ScannerAscii::new(io::stdin());
        match sc.next_u8()
        {
            Ok(i) => match i
            {
                Some(j) => match j > 1 && j < 11
                {
                    true => break j,
                    false => print!("There cannot be less than 2 or more than 10 teams\n")
                },
                None => print!("Invalid input\n")

            },
            Err(_) => {
                print!("Please enter an integer value\n");
                io::stdout().flush().unwrap();
            }
        }
    };
    print!("\n");
    for k in 0..num_teams
    {
        loop
        {
            print!("Enter name for Team {{{}}}: ", (65+k) as char);
            io::stdout().flush().unwrap();
            let mut sc = ScannerAscii::new(io::stdin());
            match sc.next_line()
            {
                Ok(i) => match i
                {
                    Some(j) => match !team_names.contains(&j)
                    {
                        true => match !j.as_bytes()[0].is_ascii_digit()
                        {
                            true => match j.as_bytes().len() > 1
                            || (j.as_bytes().len() == 1
                            && ((j.as_bytes()[0] < 65 || j.as_bytes()[0] > 65 + num_teams - 1)
                            || j.as_bytes()[0] == 65+k))
                            {
                                true =>
                                {
                                    team_names.push(j);
                                    team_keys.push(((65+k) as char).to_string());
                                    scores.push(0);
                                    break;
                                },
                                false => print!("Team name cannot match another team's letter identifier\n")
                            }
                            false => print!("Team name cannot start with number\n")
                        },
                        false => print!("Team exists with this name already\n")
                    },
                    None => print!("Team name cannot be empty\n")

                },
                Err(_) => {
                    print!("Invalid input\n");
                    io::stdout().flush().unwrap();
                }
            }
        };
    }
    print!("\nTeams are: {}", team_names[0]);
    for k in 1..num_teams
    {
        print!(", {}", team_names[k as usize]);
    }
    menu();
    loop
    {
        print!("> ");
        io::stdout().flush().unwrap();
        let mut sc = ScannerAscii::new(io::stdin());
        let text = match sc.next_line()
        {
            Ok(i) => match i
            {
                Some(j) => j,
                None =>
                {
                    print!("Invalid input\n");
                    "".to_string()
                }
            },
            Err(_) => {
                print!("Invalid input\n");
                "".to_string()
            }
        };
        if text == "undo"
        {
            match score_table.pop()
            {
                Some(op) => match op
                {
                    Operation::Score(name, score) =>
                    {
                        let mut index = 0;
                        for i in 0..(num_teams as usize)
                        {
                            if name == team_names[i]
                            {
                                index = i;
                                break;
                            }
                        }
                        scores[index] -= score;
                        print!("Undid {}: {}\n", name, score);
                    },
                    Operation::Round =>
                    {
                        round -= 1;
                        print!("Undid end of Round {} \n", round);
                    }
                },
                None => print!("Nothing to undo\n")
            }
        }
        else if text == "end round"
        {
            print!("\nEnded Round {}\n", round);
            round += 1;
            score_table.push(Operation::Round);
            print!("\nScores:\n");
            for i in 0..(num_teams as usize)
            {
                print!("{{{}}} {}: {}\n", team_keys[i], team_names[i], scores[i]);
            }
            print!("\n");
        }
        else if text == "end game"
        {
            print!("\nEnded Game\n");
            print!("\nScores:\n");
            for i in 0..(num_teams as usize)
            {
                print!("{{{}}} {}: {}\n", team_keys[i], team_names[i], scores[i]);
            }
            print!("\n");
            break;
        }
        else if text == "score"
        {
            print!("\nScores:\n");
            for i in 0..(num_teams as usize)
            {
                print!("{{{}}} {}: {}\n", team_keys[i], team_names[i], scores[i]);
            }
            print!("\n");
        }
        else if text == "menu"
        {
            menu();
        }
        else if text.starts_with("save to ")
        {
            let file = text.strip_prefix("save to ").unwrap().to_string();
            let mut file_path = "".to_string();
            if let Some(home) = home_dir() {
                file_path += home.to_str().unwrap();
            } else {
                eprintln!("Could not determine home directory");
            }
            let path_name =  file_path + "\\quiz_bowl_scores\\" + &file + ".csv";
            let path = Path::new(&path_name);
            let mut progress = !path.exists();
            let mut save_string = format!("Saving to \"{}.csv\"\n", file);
            if !progress
            {
                loop
                {
                    print!("Overwrite existing save file \"{}.csv\"? [Y/N]> ", file);
                    io::stdout().flush().unwrap();
                    sc = ScannerAscii::new(io::stdin());
                    let answer = match sc.next_line()
                    {
                        Ok(i) => match i
                        {
                            Some(j) => j,
                            None =>
                            {
                                print!("Invalid input\n");
                                "".to_string()
                            }
                        },
                        Err(_) => {
                            print!("Invalid input\n");
                            "".to_string()
                        }
                    };
                    if answer == "Y"
                    {
                        save_string = format!("Overwriting \"{}.csv\"\n", file);
                        progress = true;
                        break;
                    }
                    else if answer == "N"
                    {
                        print!("Canceled overwriting \"{}.csv\"\n", file);
                        break;
                    }
                    else
                    {
                        print!("Invalid input\n");
                    }
                }
            }
            if progress
            {
                let open_file =
                loop
                {
                    print!("Open file after writing? [Y/N]> ");
                    io::stdout().flush().unwrap();
                    sc = ScannerAscii::new(io::stdin());
                    let answer = match sc.next_line()
                    {
                        Ok(i) => match i
                        {
                            Some(j) => j,
                            None =>
                            {
                                print!("Invalid input\n");
                                "".to_string()
                            }
                        },
                        Err(_) => {
                            print!("Invalid input\n");
                            "".to_string()
                        }
                    };
                    if answer == "Y"
                    {
                        break true
                    }
                    else if answer == "N"
                    {
                        break false
                    }
                    else
                    {
                        print!("Invalid input\n");
                    }
                };
                print!("{}", save_string);
                let mut data = "Round,Question #".to_string();
                let mut temp_scores = Vec::new();
                let mut temp_total_scores = Vec::new();
                let temp_team_names = team_names.clone();
                let mut temp_score_table = score_table.clone();
                if temp_score_table.len() > 0 && temp_score_table[temp_score_table.len()-1] == Operation::Round
                {
                    temp_score_table.pop();
                }
                let mut temp_round_num = 1;
                let mut temp_question_num = 1;
                for team in temp_team_names
                {
                    data = format!("{},{}", data, team);
                    temp_scores.push(0);
                    temp_total_scores.push(0);
                }
                data += "\n";
                for item in temp_score_table
                {
                    match item
                    {
                        Operation::Score(name, score ) =>
                        {
                            let mut index = 0;
                            for i in 0..(num_teams as usize)
                            {
                                if name == team_names[i]
                                {
                                    index = i;
                                    break;
                                }
                            }
                            temp_scores[index] += score;
                            data = format!("{}{},{}", data, temp_round_num, temp_question_num);
                            for score in temp_scores.clone()
                            {
                                data = format!("{},{}", data, score);
                            }
                            data += "\n";
                            temp_question_num += 1;

                        },
                        Operation::Round =>
                        {
                            data += "\n";
                            for i in 0..(num_teams as usize)
                            {
                                temp_total_scores[i] += temp_scores[i];
                                temp_scores[i] = 0;
                            }
                            if temp_round_num == 1
                            {
                                data = format!("{}1,Total", data);
                            }
                            else
                            {
                                data = format!("{}1 to {},Total", data, temp_round_num);
                            }
                            for score in temp_total_scores.clone()
                            {
                                data = format!("{},{}", data, score);
                            }
                            data += "\n\n";
                            temp_round_num += 1;
                            temp_question_num = 1;
                        }
                    }
                }
                for i in 0..(num_teams as usize)
                {
                    temp_total_scores[i] += temp_scores[i];
                    temp_scores[i] = 0;
                }
                data = format!("{}\nFinal,Total", data);
                for score in temp_total_scores.clone()
                {
                    data = format!("{},{}", data, score);
                }
                match write_to_file(path, &data, open_file)
                {
                    Ok(_) => print!("Successfully wrote to {}\n", path_name),
                    Err(_) => print!("Failed to write to {}\n", path_name)
                }
            }
        }
        else
        {
            let re = Regex::new(r":\s*").unwrap();
            let tokens: Vec<String> = re.split(&text).map(str::to_string).collect();
            
            if tokens.len() == 2
            {
                match (tokens[1].parse::<i32>(), !tokens[1].contains('.'))
                {
                    (Ok(score), true) => {
                        let mut index = -1;
                        for i in 0..(num_teams as usize)
                        {
                            if tokens[0] == team_keys[i] || tokens[0] == team_names[i]
                            {
                                index = i as i32;
                                break;
                            }
                        }
                        if index > -1
                        {
                            if score > 1_000_000
                            {
                                print!("Cannot input score greater than 1000000\n");
                            }
                            else if score < -1_000_000
                            {
                                print!("Cannot input score less than -1000000\n");
                            }
                            else
                            {
                                if scores[index as usize] + score > 1_000_000_000
                                {
                                    print!("Total score cannot be greater than 1000000000\n");
                                }
                                else if scores[index as usize] + score < -1_000_000_000
                                {
                                    print!("Total score cannot be less than -1000000000\n");
                                }
                                else
                                {
                                    scores[index as usize] += score;
                                    score_table.push(Operation::Score(team_names[index as usize].clone(), score));
                                }
                            }
                        }
                        else
                        {
                            print!("{} is not a team\n", tokens[0]);
                        }

                    },
                    _ => print!("Score must be integer\n")
                }
            }
            else
            {
                print!("Unknown command\n");
            }
        }
    }

}

fn menu()
{
    print!("\n\n");
    print!("A team can be given a score with:\n");
    print!("   [Name]: [Score]\n");
    print!("   [Identifier]: [Score]\n");
    print!("A score can be undone with:\n");
    print!("   undo\n");
    print!("A round can be ended with:\n");
    print!("   end round\n");
    print!("The game can be ended with:\n");
    print!("   end game\n");
    print!("Scores can be printed with:\n");
    print!("   score\n");
    print!("Scores can be saved with:\n");
    print!("   save to [Filename]\n");
    print!("Instruction menu can be reviewed with:\n");
    print!("   menu\n\n");
}

fn write_to_file(path: &Path, content: &str, open_file: bool) -> std::io::Result<()>
{
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    let mut file = File::create(path)?;

    file.write_all(content.as_bytes())?;
    if open_file
    {
        _ = open(path);
    }

    Ok(())
}