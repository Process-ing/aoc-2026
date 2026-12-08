use std::{collections::HashMap, io::{self, BufRead}};

use z3::{Solver, ast::Real};

#[derive(Debug, Clone, PartialEq)]
enum Instruction {
    At(String, i32, i32),
    From(String, i32, i32, String),
    Between(String, String, String)
}

#[derive(Debug)]
struct ParseInstructionsError;

fn read_instructions() -> Result<Vec<Instruction>, ParseInstructionsError> {
    let stdin = io::stdin();
    let lines = stdin.lock().lines();

    #[inline]
    fn parse_loc_name(name: &str) -> Result<String, ParseInstructionsError> {
        if name.chars().all(|c| c.is_ascii_uppercase()) {
            Ok(name.to_owned())
        } else {
            Err(ParseInstructionsError)
        }
    }

    #[inline]
    fn parse_coords(coords: &str) -> Result<(i32, i32), ParseInstructionsError> {
        let (x_str, y_str) = coords.split_once(',')
            .ok_or_else(|| ParseInstructionsError)?;

        let x = x_str.parse().map_err(|_| ParseInstructionsError)?;
        let y = y_str.parse().map_err(|_| ParseInstructionsError)?;

        Ok((x, y))
    }

    fn parse_instruction(line: &str) -> Result<Instruction, ParseInstructionsError> {
        let (loc_name, inst_str) = line.split_once(" is ")
            .ok_or_else(|| ParseInstructionsError)?;

        let loc = parse_loc_name(loc_name)?;
        
        if let Some(pos) = inst_str.strip_prefix("at ") {  // "is at ..." instruction
            let (x, y) = parse_coords(pos)?;
            return Ok(Instruction::At(loc, x, y));
        }
        
        if let Some((delta, other_name)) = inst_str.split_once(" from ") {  // "is ... from ..." instruction
            let (dx, dy) = parse_coords(delta)?;
            let other = parse_loc_name(other_name)?;
            return Ok(Instruction::From(loc, dx, dy, other));
        }
        
        if let Some(inst_str) = inst_str.strip_prefix("between ") {  // "is between ... and ..." instruction
            let (a_name, b_name) = inst_str.split_once(" and ")
                .ok_or_else(|| ParseInstructionsError)?;

            let a = parse_loc_name(a_name)?;
            let b = parse_loc_name(b_name)?;
            return Ok(Instruction::Between(loc, a, b));
        }
        
        Err(ParseInstructionsError)
    }


    lines.map(|line| line.map_err(|_| ParseInstructionsError))
        .map(|line| line.and_then(|l| parse_instruction(&l)))
        .collect()
}

#[inline]
fn r(n: i32) -> Real {
    Real::from_rational(n as i64, 1)
}

fn create_model(instructions: Vec<Instruction>) -> (HashMap<String, (Real, Real)>, Solver) {
    let mut variable_map = HashMap::new();
    let solver = Solver::new();

    let mut ensure_var = |var: &str| {
        if !variable_map.contains_key(var) {
            let (xname, yname) = ("X".to_owned() + var, "Y".to_owned() + var);
            let model_vars = (Real::fresh_const(&xname), Real::fresh_const(&yname));
            variable_map.insert(var.to_owned(), model_vars);
        }
    };

    for inst in &instructions {
        match inst {
            Instruction::At(a, _, _) => {
                ensure_var(a);
            },

            Instruction::From(a, _, _, b) => {
                ensure_var(a); ensure_var(b);
            }

            Instruction::Between(a, b, c) => {
                ensure_var(a); ensure_var(b); ensure_var(c);
            }
        };
    }

    for inst in instructions {
        match inst {
            Instruction::At(a, x, y) => {
                let (xa, ya) = &variable_map[&a];
                
                solver.assert(xa.eq(r(x)));
                solver.assert(ya.eq(r(y)));
            },

            Instruction::From(a, dx, dy, b) => {
                let (xa, ya) = &variable_map[&a];
                let (xb, yb) = &variable_map[&b];

                solver.assert(xa.eq(xb + r(dx)));
                solver.assert(ya.eq(yb + r(dy)));
            }

            Instruction::Between(a, b, c) => {
                let (xa, ya) = &variable_map[&a];
                let (xb, yb) = &variable_map[&b];
                let (xc, yc) = &variable_map[&c];

                solver.assert((xa * r(2)).eq(xb + xc));
                solver.assert((ya * r(2)).eq(yb + yc));
            }
        };
    }

    (variable_map, solver)
}

#[derive(Debug)]
struct LocationNotFoundError;

fn find_position(model: &(HashMap<String, (Real, Real)>, Solver), location: &str) -> Result<(i32, i32), LocationNotFoundError> {
    let (var_map, solver) = model;

    let (x_var, y_var) = var_map.get(location)
        .ok_or_else(|| LocationNotFoundError)?;

    let solution: Vec<i32> = solver.solutions([x_var, y_var], true)
        .next().ok_or_else(|| LocationNotFoundError)?
        .iter().map(Real::as_rational)
        .map(|r| r.unwrap().0 as i32)
        .collect();

    return Ok((solution[0], solution[1]));
}

fn main() {
    let instructions = read_instructions().expect("Could not read instructions from input");
    let model = create_model(instructions); 

    let (x1, y1) = find_position(&model, "SHOVEL").expect("Could not find shovel position");
    println!("Answer 1: {x1},{y1}");

    let (x2, y2) = find_position(&model, "X").expect("Could not find barrel position");
    println!("Answer 2: {x2},{y2}");    
}
