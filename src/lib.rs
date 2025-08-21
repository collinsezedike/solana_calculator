use borsh::{ BorshDeserialize, BorshSerialize };
use solana_program::{
    account_info::AccountInfo,
    entrypoint,
    entrypoint::ProgramResult,
    msg,
    program_error::ProgramError,
    pubkey::Pubkey,
};

// Program entrypoint
entrypoint!(process_instruction);

// Function to route instructions to the correct handler
pub fn process_instruction(
    _program_id: &Pubkey,
    _accounts: &[AccountInfo],
    instruction_data: &[u8]
) -> ProgramResult {
    // Unpack instruction data
    let instruction = CalculatorInstruction::try_from_slice(instruction_data).map_err(
        |_| ProgramError::InvalidInstructionData
    )?;

    // Match instruction type
    // 0 - add
    // 1 - subtract
    // 2 - multiply
    // 3 - divide
    // 4 - modulus
    // 5 - power
    (match instruction.operation {
        0 => add(instruction.num_1, instruction.num_2),
        1 => subtract(instruction.num_1, instruction.num_2),
        2 => multiply(instruction.num_1, instruction.num_2),
        3 => divide(instruction.num_1, instruction.num_2),
        4 => modulo(instruction.num_1, instruction.num_2),
        5 => power(instruction.num_1, instruction.num_2),
        _ => Err(ProgramError::InvalidInstructionData),
    })?;

    Ok(())
}

// Instructions that our program can execute
#[derive(BorshSerialize, BorshDeserialize, Debug)]
pub struct CalculatorInstruction {
    operation: u8,
    num_1: u64,
    num_2: u64,
}

fn add(x: u64, y: u64) -> ProgramResult {
    let sum = x.checked_add(y).ok_or(ProgramError::InvalidInstructionData)?;
    msg!("{} + {} equals {}", x, y, sum);
    Ok(())
}

fn subtract(x: u64, y: u64) -> ProgramResult {
    let difference = x.checked_sub(y).ok_or(ProgramError::InvalidInstructionData)?;
    msg!("{} - {} equals {}", x, y, difference);
    Ok(())
}

fn multiply(x: u64, y: u64) -> ProgramResult {
    let product = x.checked_mul(y).ok_or(ProgramError::InvalidInstructionData)?;
    msg!("{} * {} equals {}", x, y, product);
    Ok(())
}

fn divide(x: u64, y: u64) -> ProgramResult {
    if y <= 0 {
        return Err(ProgramError::InvalidInstructionData);
    }
    let quotient = x.checked_div(y).ok_or(ProgramError::InvalidInstructionData)?;
    msg!("{} / {} equals {}", x, y, quotient);
    Ok(())
}

fn modulo(x: u64, y: u64) -> ProgramResult {
    if y <= 0 {
        return Err(ProgramError::InvalidInstructionData);
    }
    let remainder = x % y;
    msg!("{} modulo {} equals {}", x, y, remainder);
    Ok(())
}

fn power(x: u64, y: u64) -> ProgramResult {
    if y <= 0 {
        return Err(ProgramError::InvalidInstructionData);
    }
    let power = x.pow(y as u32);
    msg!("{} raised to power {} equals {}", x, y, power);
    Ok(())
}
