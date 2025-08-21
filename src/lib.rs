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

#[cfg(test)]
mod test {
    use super::*;
    use litesvm::LiteSVM;
    use solana_sdk::{
        instruction::Instruction,
        message::Message,
        signature::{ Keypair, Signer },
        transaction::Transaction,
    };

    #[test]
    fn test_calculator_operations() {
        // Create a new LiteSVM instance
        let mut svm = LiteSVM::new();

        // Create a keypair for the transaction payer
        let payer = Keypair::new();

        // Airdrop some lamports to the payer
        svm.airdrop(&payer.pubkey(), 1_000_000_000).unwrap();

        // Load our program
        let program_keypair = Keypair::new();
        let program_id = program_keypair.pubkey();
        svm.add_program_from_file(program_id, "target/deploy/solana_calculator.so").unwrap();

        let add_ixn_data = borsh
            ::to_vec(&(CalculatorInstruction { operation: 0, num_1: 32, num_2: 21 }))
            .expect("Failed to serialize instruction");

        let add_instruction = Instruction::new_with_bytes(program_id, &add_ixn_data, vec![]);

        let sub_ixn_data = borsh
            ::to_vec(&(CalculatorInstruction { operation: 1, num_1: 66, num_2: 14 }))
            .expect("Failed to serialize instruction");

        let sub_instruction = Instruction::new_with_bytes(program_id, &sub_ixn_data, vec![]);

        let mul_ixn_data = borsh
            ::to_vec(&(CalculatorInstruction { operation: 2, num_1: 73, num_2: 6 }))
            .expect("Failed to serialize instruction");

        let mul_instruction = Instruction::new_with_bytes(program_id, &mul_ixn_data, vec![]);

        let div_ixn_data = borsh
            ::to_vec(&(CalculatorInstruction { operation: 3, num_1: 512, num_2: 16 }))
            .expect("Failed to serialize instruction");

        let div_instruction = Instruction::new_with_bytes(program_id, &div_ixn_data, vec![]);

        let mod_ixn_data = borsh
            ::to_vec(&(CalculatorInstruction { operation: 4, num_1: 65, num_2: 11 }))
            .expect("Failed to serialize instruction");

        let mod_instruction = Instruction::new_with_bytes(program_id, &mod_ixn_data, vec![]);

        let pow_ixn_data = borsh
            ::to_vec(&(CalculatorInstruction { operation: 5, num_1: 2, num_2: 8 }))
            .expect("Failed to serialize instruction");

        let pow_instruction = Instruction::new_with_bytes(program_id, &pow_ixn_data, vec![]);

        // Create transaction
        let message = Message::new(
            &[
                add_instruction,
                sub_instruction,
                mul_instruction,
                div_instruction,
                mod_instruction,
                pow_instruction,
            ],
            Some(&payer.pubkey())
        );
        let transaction = Transaction::new(&[&payer], message, svm.latest_blockhash());

        // Send transaction
        let result = svm.send_transaction(transaction);
        assert!(result.is_ok(), "Add transaction should succeed");

        let logs = result.unwrap().logs;
        println!("Transaction logs:\n{:#?}", logs);
    }
}
