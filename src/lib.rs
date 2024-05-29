mod error;
mod instruction;
mod state;

use borsh::{BorshDeserialize, BorshSerialize};
pub use error::*;
pub use instruction::*;
use solana_program::program_pack::Sealed;
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    borsh1, entrypoint,
    entrypoint::ProgramResult,
    instruction::{AccountMeta, Instruction},
    msg,
    program_error::ProgramError,
    program_pack::{IsInitialized, Pack},
    pubkey::Pubkey,
    system_instruction,
    sysvar::{rent::Rent, Sysvar},
};
pub use state::*;
#[allow(unused_imports)]
#[allow(unused_variables)]
use std::ops::Add;
use std::ops::{Div, Mul};

use spl_token::{
    self, instruction as token_instruction,
    state::{Account as TokenAccount, Mint},
};

use num_derive;
use solana_program::decode_error::DecodeError;
use solana_program::program::{invoke, invoke_signed};
use solana_program::program_error::PrintProgramError;
use solana_sdk::signature::Keypair;
use solana_sdk::signer::Signer;
use spl_token::state::Account;

entrypoint!(process_instruction);
fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    _instruction_data: &[u8],
) -> ProgramResult {
    msg!("process_instruction");
    if let Err(error) = Processor::process(program_id, accounts, _instruction_data) {
        msg!("Error: {:?}", error);
        return Err(error);
    }
    Ok(())
}

pub struct Processor;

impl Processor {
    pub fn process(
        program_id: &Pubkey,
        accounts: &[AccountInfo],
        instruction_data: &[u8],
    ) -> ProgramResult {
        let instruction = EngageInstruction::unpack(instruction_data)?;
        match instruction {
            EngageInstruction::InitializeAccount => {
                msg!("Instruction: InitializeAccount");
                Self::process_initialize_account(program_id, accounts)
            }
            EngageInstruction::MintTo { amount } => {
                msg!("Instruction: MintTo");
                Self::process_buy_to(program_id, accounts, amount)
            }
            EngageInstruction::PublishDevice {
                authority,
                total_supply,
                swap_token,
                device_key,
                interest_rate,
                meta_data,
            } => {
                msg!("Instruction: PublishDevice device_key{:?}", device_key);
                let publish_device = WeiLandDevice {
                    is_initialized: false,
                    is_start: false,
                    authority,
                    device_key,
                    bump: 0,
                    pool_token: Pubkey::new_unique(),
                    total_supply,
                    current_supply: 0,
                    swap_token,
                    interest_rate,
                    total_reward: 0,
                    meta_data,
                };
                Self::process_publish_device(program_id, accounts, publish_device)
            }
            EngageInstruction::Initialize { admin } => {
                msg!("Instruction: Initialize");
                Self::initialize(accounts, admin, program_id)
            }
            EngageInstruction::AddOperator { operator } => {
                msg!("Instruction: AddOperator");
                Self::add_operator(accounts, operator)
            }
            EngageInstruction::RemoveOperator { operator } => {
                msg!("Instruction: RemoveOperator");
                Self::remove_operator(accounts, operator)
            }
            EngageInstruction::InitializeRewardPool { total_supply } => {
                msg!("Instruction: Initializereward_pool");
                Self::initialize_reward_pool(accounts, total_supply, program_id)
            }
            EngageInstruction::StartMint => {
                msg!("Instruction: StartMint");
                Self::start_mint(accounts)
            }
            EngageInstruction::UploadReward { amount } => {
                msg!("Instruction: UploadReward");
                Self::upload_reward(accounts, amount)
            }
            EngageInstruction::ClaimReward { amount } => {
                msg!("Instruction: ClaimReward");
                Self::claim_reward(accounts)
            }
            EngageInstruction::WithdrawReward { amount } => {
                msg!("Instruction: WithdrawReward");
                Self::withdraw_reward(accounts, amount, program_id)
            }
            EngageInstruction::TransferShare => {
                msg!("Instruction: TransferShare");
                Self::transfer_share(accounts, program_id)
            }
            EngageInstruction::CloseNode => {
                msg!("Instruction: CloseNode");
                Self::close_node(accounts)
            }
            EngageInstruction::OpenNode => {
                msg!("Instruction: OpenNode");
                Self::open_node(accounts)
            }
            EngageInstruction::AddNode { node_key } => {
                msg!("Instruction: AddNode");
                Self::add_node(accounts, node_key, program_id)
            }
        }
    }
    fn add_node(accounts: &[AccountInfo], node_key: Pubkey, program_id: &Pubkey) -> ProgramResult {
        //0. admin_account 1. contract_account 2. node_account 3. system_program 4. rent_account
        let account_info_iter = &mut accounts.iter();
        let admin_account = next_account_info(account_info_iter)?;
        let contract_info = next_account_info(account_info_iter)?;
        let node_info = next_account_info(account_info_iter)?;
        let system_program_info = next_account_info(account_info_iter)?;
        let rent_account = next_account_info(account_info_iter)?;
        let rent = &Rent::from_account_info(rent_account)?;

        require!(
            admin_account.is_signer,
            ProgramError::MissingRequiredSignature,
            "Missing admin signature"
        );
        let contract = Contract::unpack_from_slice(&contract_info.data.borrow())?;
        require!(
            contract.admin == *admin_account.key,
            ProgramError::InvalidAccountData,
            "Invalid contract owner"
        );
        require!(
            node_info.data.borrow().is_empty(),
            ProgramError::InvalidAccountData,
            "Invalid node account"
        );

         let (node_pda,bump_seed) = Pubkey::find_program_address(&[b"node", node_key.as_ref()], program_id);
        msg!("debug {:?}, {:?} nodekey {:?}",node_info.key, node_pda, node_key);
        require!(
            node_info.key == &node_pda,
            ProgramError::InvalidAccountData,
            "Invalid node account"
        );

        let lamports = rent.minimum_balance(Node::LEN);

        let create_account_tx = system_instruction::create_account(
            admin_account.key,
            &node_pda,
            lamports,
            Node::LEN.try_into().unwrap(),
            program_id,
        );

        invoke_signed(
            &create_account_tx,
            &[
                admin_account.clone(),
                node_info.clone(),
                system_program_info.clone(),
            ],
            &[&[b"node", node_key.as_ref(), &[bump_seed]]],
        )?;
        let node = Node {
            is_initialized: true,
            admin: *admin_account.key,
            operator:node_key,
            status: true,
        };
        Node::pack_into_slice(&node, &mut node_info.data.borrow_mut());

        Ok(())
    }
    fn close_node(accounts: &[AccountInfo]) -> ProgramResult {
        //0. admin_account 1. contract_account 2. node_account
        let account_info_iter = &mut accounts.iter();
        let admin_account = next_account_info(account_info_iter)?;
        let contract_info = next_account_info(account_info_iter)?;
        let node_info = next_account_info(account_info_iter)?;
        require!(
            admin_account.is_signer,
            ProgramError::MissingRequiredSignature,
            "Missing admin signature"
        );
        let contract = Contract::unpack_from_slice(&contract_info.data.borrow())?;
        require!(
            contract.admin == *admin_account.key,
            ProgramError::InvalidAccountData,
            "Invalid contract owner"
        );
        require!(!node_info.data.borrow().is_empty(), ProgramError::InvalidAccountData, "Invalid node account");
           let mut node = Node::unpack_from_slice(&node_info.data.borrow()).unwrap();
        require!(node.admin == *admin_account.key, ProgramError::InvalidAccountData, "Invalid node owner");
        node.status = false;
        Node::pack_into_slice(&node, &mut node_info.data.borrow_mut());
        Ok(())
    }
    fn open_node(accounts: &[AccountInfo]) -> ProgramResult {
        //0. admin_account 1. contract_account 2. node_account
        let account_info_iter = &mut accounts.iter();
        let admin_account = next_account_info(account_info_iter)?;
        let contract_info = next_account_info(account_info_iter)?;
        let node_info = next_account_info(account_info_iter)?;
        require!(
            admin_account.is_signer,
            ProgramError::MissingRequiredSignature,
            "Missing admin signature"
        );
        let contract = Contract::unpack_from_slice(&contract_info.data.borrow())?;
        require!(
            contract.admin == *admin_account.key,
            ProgramError::InvalidAccountData,
            "Invalid contract owner"
        );
        require!(
            !node_info.data.borrow().is_empty(),
            ProgramError::InvalidAccountData,
            "Invalid node account"
        );
        let mut node = Node::unpack_from_slice(&node_info.data.borrow()).unwrap();
        require!(
            node.admin == *admin_account.key,
            ProgramError::InvalidAccountData,
            "Invalid node owner"
        );
        node.status = true;
        Node::pack_into_slice(&node, &mut node_info.data.borrow_mut());
        Ok(())
    }
    fn withdraw_reward(
        accounts: &[AccountInfo],
        amount: u64,
        program_id: &Pubkey,
    ) -> ProgramResult {
        //0. admin_account 1. share_info 2. reward_pool_info 3. token_holder_info 4. user_token_holder_info 5. mint_info 6. token_program_info
        let account_info_iter = &mut accounts.iter();
        let admin_account = next_account_info(account_info_iter)?;
        let share_info = next_account_info(account_info_iter)?;
        let reward_pool_info = next_account_info(account_info_iter)?;
        let token_holder_info = next_account_info(account_info_iter)?;
        let user_token_holder_info = next_account_info(account_info_iter)?;
        let mint_info = next_account_info(account_info_iter)?;
        let token_program_info = next_account_info(account_info_iter)?;
        require!(
            admin_account.is_signer,
            ProgramError::MissingRequiredSignature,
            "Missing admin signature"
        );
        let mut share = Share::unpack_from_slice(&share_info.data.borrow()).unwrap();
        require!(
            share.is_initialized,
            ProgramError::InvalidAccountData,
            "Invalid share account"
        );
        require!(
            share.authority == *admin_account.key,
            AssetError::InvalidDeviceOwner,
            "Invalid authority owner"
        );
        msg!(
            "share.reward {:?}, withdraw amount {:?}",
            share.reward,
            amount
        );
        require!(
            share.reward >= amount,
            ProgramError::InsufficientFunds,
            "Insufficient funds"
        );
        let mut reward_pool =
            RewardTokenPool::unpack_from_slice(&reward_pool_info.data.borrow()).unwrap();
        require!(
            reward_pool.is_initialized,
            ProgramError::InvalidAccountData,
            "Invalid reward pool owner"
        );
        require!(
            reward_pool.mint_address == *mint_info.key,
            AssetError::InvalidDeviceOwner,
            "Invalid mint_address owner"
        );
        let token = TokenAccount::unpack_from_slice(&token_holder_info.data.borrow()).unwrap();
        require!(
            token.mint == *mint_info.key,
            AssetError::InvalidDeviceOwner,
            "Invalid token_holder_info address"
        );
        require!(
            token.amount >= amount,
            ProgramError::InsufficientFunds,
            "Insufficient funds"
        );
        msg!(
            "token information {:?} reward_pool_info key {:?}",
            token,
            reward_pool_info.key
        );
        //judge use whether own token account
        let (pool_pda, bump_seed) = Pubkey::find_program_address(&[b"reword_pool"], program_id);
        require!(
            reward_pool_info.key == &pool_pda,
            AssetError::InvalidDeviceOwner,
            "Invalid device owner"
        );
        require!(
            !user_token_holder_info.data.borrow().is_empty(),
            ProgramError::InvalidAccountData,
            "Invalid user token holder account"
        );
        let inx = spl_token::instruction::transfer_checked(
            token_program_info.key,
            token_holder_info.key,
            mint_info.key,
            &user_token_holder_info.key,
            &reward_pool_info.key,
            &[&reward_pool_info.key],
            amount,
            9,
        )?;
        invoke_signed(
            &inx,
            &[
                token_holder_info.clone(),
                mint_info.clone(),
                user_token_holder_info.clone(),
                reward_pool_info.clone(),
                token_program_info.clone(),
            ],
            &[&[b"reword_pool", &[bump_seed]]],
        )?;
        share.reward = share.reward.checked_sub(amount).unwrap();
        reward_pool.remain_reward = reward_pool.remain_reward.checked_sub(amount).unwrap();
        Share::pack_into_slice(&share, &mut share_info.data.borrow_mut());
        RewardTokenPool::pack_into_slice(&reward_pool, &mut reward_pool_info.data.borrow_mut());
        Ok(())
    }
    fn claim_reward(accounts: &[AccountInfo]) -> ProgramResult
    {
        ///0. admin_account 1. device_info 2. share_info
        let account_info_iter = &mut accounts.iter();
        let admin_account = next_account_info(account_info_iter)?;
        let device_info = next_account_info(account_info_iter)?;
        let share_info = next_account_info(account_info_iter)?;
        require!(
            admin_account.is_signer,
            ProgramError::MissingRequiredSignature,
            "Missing admin signature"
        );
        let mut device = WeiLandDevice::unpack_from_slice(&device_info.data.borrow())?;
        require!(
            device.is_start,
            ProgramError::InvalidAccountData,
            "Invalid device owner"
        );

        let mut share = Share::unpack_from_slice(&share_info.data.borrow()).unwrap();
        require!(
            share.is_initialized,
            ProgramError::InvalidAccountData,
            "Invalid share account"
        );
        msg!("share.reward {:?}", share.reward);
        require!(
            device.total_reward > share.total_reward,
            AssetError::NoCanClaimReward,
            "Insufficient funds"
        );
        //share own device
        require!(
            share.device == *device_info.key,
            AssetError::InvalidDeviceOwner,
            "Invalid device owner"
        );
        //share owner is sender
        require!(
            share.authority == *admin_account.key,
            AssetError::InvalidDeviceOwner,
            "Invalid device owner"
        );
        //转化为f64进行计算
        let rate = (share.amount as f64).div(device.total_supply as f64);

        let add_reward = device.total_reward - share.total_reward;
        let reward = (add_reward as f64).mul(rate);
        //add reward to share
        msg!(
            "add reward {:?}, reward {:?}, rate{:?}",
            add_reward,
            reward,
            rate
        );

        share.reward = share.reward.checked_add(reward.floor() as u64).unwrap();
        //update the  last device reward
        share.total_reward = device.total_reward;
        //update the share
        Share::pack_into_slice(&share, &mut share_info.data.borrow_mut());
        Ok(())
    }
    fn transfer_share(accounts: &[AccountInfo], program_id: &Pubkey) -> ProgramResult
    {

        let account_info_iter = &mut accounts.iter();
        let from_account = next_account_info(account_info_iter)?;
        let to_account = next_account_info(account_info_iter)?;
        let share_info = next_account_info(account_info_iter)?;

        require!(
            from_account.is_signer,
            ProgramError::MissingRequiredSignature,
            "Missing from signature"
        );
        let mut share = Share::unpack_from_slice(&share_info.data.borrow()).unwrap();
        require!(
            share.is_initialized,
            ProgramError::InvalidAccountData,
            "Invalid share account"
        );
        require!(
            share.authority == *from_account.key,
            AssetError::InvalidDeviceOwner,
            "Invalid device owner"
        );
        //before transfer share , do the share need be claim reward?
        share.authority = *to_account.key;

        Share::pack_into_slice(&share, &mut share_info.data.borrow_mut());

        Ok(())
    }
    fn start_mint(accounts: &[AccountInfo]) -> ProgramResult
    {
        let account_info_iter = &mut accounts.iter();
        let admin_account = next_account_info(account_info_iter)?;
        let device_info = next_account_info(account_info_iter)?;
        require!(
            admin_account.is_signer,
            ProgramError::MissingRequiredSignature,
            "Missing admin signature"
        );
        let mut device = WeiLandDevice::unpack_from_slice(&device_info.data.borrow())?;
        require!(
            device.authority == *admin_account.key,
            ProgramError::InvalidAccountData,
            "Invalid contract owner"
        );
        require!(
            device.is_initialized,
            ProgramError::InvalidAccountData,
            "Invalid contract owner"
        );
        device.is_start = true;
        device.pack_into_slice(&mut device_info.data.borrow_mut());
        Ok(())
    }
    fn upload_reward(accounts: &[AccountInfo], reward: u64) -> ProgramResult
    {
        //上传账户必须是管理员账户， 设备账户必须符合，
        //0. admin_account 1. node_account  2. device_info 3. reward_pool_account
        let account_info_iter = &mut accounts.iter();
        let admin_account = next_account_info(account_info_iter)?;
        let node_account = next_account_info(account_info_iter)?;
        let device_info = next_account_info(account_info_iter)?;
        let reward_pool_account = next_account_info(account_info_iter)?;
        require!(
            admin_account.is_signer,
            ProgramError::MissingRequiredSignature,
            "Missing admin signature"
        );
        let node = Node::unpack_from_slice(&node_account.data.borrow()).unwrap();

        require!(
            node.operator == *admin_account.key,
            ProgramError::InvalidAccountData,
            "Invalid contract owner"
        );

        let mut device = WeiLandDevice::unpack_from_slice(&device_info.data.borrow())?;
        require!(
            device.is_start,
            ProgramError::InvalidAccountData,
            "device dose not  start"
        );
        let mut reward_pool =
            RewardTokenPool::unpack_from_slice(&reward_pool_account.data.borrow())?;
        require!(
            reward_pool.is_initialized,
            ProgramError::InvalidAccountData,
            "Invalid reward pool owner"
        );
        require!(
            reward_pool.remain_reward >= reward,
            ProgramError::InsufficientFunds,
            "reward pool insufficient funds"
        );
        device.total_reward = device.total_reward.checked_add(reward).unwrap();
        reward_pool.remain_reward = reward_pool.remain_reward.checked_sub(reward).unwrap();
        device.pack_into_slice(&mut device_info.data.borrow_mut());
        reward_pool.pack_into_slice(&mut reward_pool_account.data.borrow_mut());
        Ok(())
    }
    fn initialize_reward_pool(
        accounts: &[AccountInfo],
        total_supply: u64,
        program_id: &Pubkey,
    ) -> ProgramResult
    {
        let account_info_iter = &mut accounts.iter();
        //1 admin account 2 from account 3 mint account 4 reward pool account 5 to account 6 system program 7 token program 8 rent
        let admin_account = next_account_info(account_info_iter)?; //发起者 ，token发起的拥有者
        let from_account = next_account_info(account_info_iter)?; //token holder address
        let mint_account = next_account_info(account_info_iter)?; //token mint address
        let reward_pool_account = next_account_info(account_info_iter)?; //奖励池账户
        let to = next_account_info(account_info_iter)?; //pda account pool token holder
        let system_program_info = next_account_info(account_info_iter)?; //创建账号使用
        let token_program_info = next_account_info(account_info_iter)?; //token program 交易token
        let rent_account = next_account_info(account_info_iter)?;
        let rent = &Rent::from_account_info(rent_account)?;
        require!(
            admin_account.is_signer,
            ProgramError::MissingRequiredSignature,
            "Missing admin signature"
        );
        require!(
            from_account.owner == token_program_info.key,
            ProgramError::InvalidAccountData,
            "Invalid token account owner"
        );
        let from_holder = Account::unpack_from_slice(&from_account.data.borrow()).unwrap();
        require!(
            from_holder.mint == *mint_account.key,
            ProgramError::InvalidAccountData,
            "Invalid mint account"
        );
        require!(
            from_holder.owner == *admin_account.key,
            ProgramError::InvalidAccountData,
            "Invalid mint account owner"
        );
        require!(
            from_holder.amount >= total_supply,
            ProgramError::InvalidAccountData,
            "Invalid mint account amount"
        );
        require!(
            to.data.borrow().is_empty(),
            ProgramError::InvalidAccountData,
            "Invalid pool  token holder account"
        );
        require!(
            reward_pool_account.data.borrow().is_empty(),
            ProgramError::InvalidAccountData,
            "Invalid pool account"
        );
        let (pda, bump_seed) = Pubkey::find_program_address(&[b"reword_pool"], program_id);
        require!(
            reward_pool_account.key == &pda,
            ProgramError::InvalidAccountData,
            "Invalid pool account"
        );
        msg!("reward_pool_account parse over");
        let pda_lamports = rent.minimum_balance(RewardTokenPool::LEN);
        let create_pool_tx = system_instruction::create_account(
            admin_account.key,
            &pda,
            pda_lamports,
            RewardTokenPool::LEN.try_into().unwrap(),
            program_id,
        );
        invoke_signed(
            &create_pool_tx,
            &[
                admin_account.clone(),
                reward_pool_account.clone(),
                system_program_info.clone(),
            ],
            &[&[b"reword_pool", &[bump_seed]]],
        )?;
        //创建poll token holder 账户
        let (holder_pda, holder_bump_seed) =
            Pubkey::find_program_address(&[b"reword_pool", &pda.as_ref()], program_id);
        require!(
            to.key == &holder_pda,
            ProgramError::InvalidAccountData,
            "Invalid pool account"
        );
        let account_lamports = rent.minimum_balance(Account::LEN);
        let create_account_tx = system_instruction::create_account(
            admin_account.key,
            &holder_pda,
            account_lamports,
            Account::LEN.try_into().unwrap(),
            token_program_info.key,
        );
        invoke_signed(
            &create_account_tx,
            &[
                admin_account.clone(),
                to.clone(),
                system_program_info.clone(),
            ],
            &[&[b"reword_pool", &pda.as_ref(), &[holder_bump_seed]]],
        )?;
        invoke(
            &spl_token::instruction::initialize_immutable_owner(
                token_program_info.key,
                &holder_pda,
            )?,
            &[to.clone(), token_program_info.clone()],
        )?;
        let tka = TokenAccount::unpack_from_slice(&to.data.borrow()).unwrap();

        msg!("reward_pool_account parse over {:?}", tka);
        let init_instruct = spl_token::instruction::initialize_account3(
            token_program_info.key,
            &holder_pda,
            &mint_account.key,
            &pda,
        )?;
        invoke(&init_instruct, &[to.clone(), mint_account.clone()])?;

        //交易奖励到奖励池
        let transfer_tx = token_instruction::transfer(
            token_program_info.key,
            from_account.key,
            &holder_pda,
            admin_account.key,
            &[&admin_account.key],
            total_supply,
        )?;
        invoke(
            &transfer_tx,
            &[
                from_account.clone(),
                to.clone(),
                admin_account.clone(),
                token_program_info.clone(),
            ],
        )?;

        let mut reward_pool =
            RewardTokenPool::unpack_from_slice(&reward_pool_account.data.borrow()).unwrap();
        reward_pool.total_reward = total_supply;
        reward_pool.remain_reward = total_supply;
        reward_pool.holder_address = holder_pda;
        reward_pool.mint_address = *mint_account.key;
        reward_pool.is_initialized = true;
        reward_pool.pack_into_slice(&mut reward_pool_account.data.borrow_mut());

        Ok(())
    }
    fn add_operator(accounts: &[AccountInfo], operator: Pubkey) -> ProgramResult
    {
        let account_info_iter = &mut accounts.iter();
        let account = next_account_info(account_info_iter)?;
        let admin_account = next_account_info(account_info_iter)?;
        if !admin_account.is_signer {
            return Err(ProgramError::MissingRequiredSignature);
        }
        let mut contract = Contract::unpack_from_slice(&account.data.borrow())?;
        msg!("add_operator: {:?}", contract);
        if contract.admin != *admin_account.key {
            return Err(ProgramError::IllegalOwner);
        }
        if contract.operators.len() >= 10 {
            return Err(ProgramError::AccountDataTooSmall);
        }
        contract.operators.push(operator);
        Contract::pack_into_slice(&contract, &mut account.data.borrow_mut());
        Ok(())
    }

    fn remove_operator(accounts: &[AccountInfo], operator: Pubkey) -> ProgramResult
    {
        let account_info_iter = &mut accounts.iter();
        let account = next_account_info(account_info_iter)?;
        let admin_account = next_account_info(account_info_iter)?;
        if !admin_account.is_signer {
            return Err(ProgramError::MissingRequiredSignature);
        }
        let mut contract = Contract::unpack_from_slice(&account.data.borrow())?;
        if contract.admin != *admin_account.key {
            return Err(ProgramError::InvalidAccountData);
        }
        contract.operators.retain(|&x| x != operator);
        Contract::pack_into_slice(&contract, &mut account.data.borrow_mut());
        Ok(())
    }

    fn initialize(accounts: &[AccountInfo], admin: Pubkey, program_id: &Pubkey) -> ProgramResult
    {
        let account_info_iter = &mut accounts.iter();
        let account = next_account_info(account_info_iter)?;
        let admin_account = next_account_info(account_info_iter)?;
        let token_program_info = next_account_info(account_info_iter)?;
        let rent_account = next_account_info(account_info_iter)?;
        let rent = &Rent::from_account_info(rent_account)?;
        if !admin_account.is_signer {
            return Err(ProgramError::MissingRequiredSignature);
        }
        if admin_account.key != &admin {
            return Err(ProgramError::IllegalOwner);
        }
        let (pda, bump_seed) = Pubkey::find_program_address(&[b"weiland_contract"], program_id);
        if account.key != &pda {
            return Err(ProgramError::InvalidAccountData);
        }

        if Contract::unpack_from_slice(&account.data.borrow()).is_ok() {
            return Err(ProgramError::AccountAlreadyInitialized);
        }
        let pda_lamports = rent.minimum_balance(Contract::LEN);
        //创建账户
        //创建pda账户
        let create_account_tx = system_instruction::create_account(
            admin_account.key,
            &pda,
            pda_lamports,
            Contract::LEN.try_into().unwrap(),
            program_id,
        );

        invoke_signed(
            &create_account_tx,
            &[
                admin_account.clone(),
                account.clone(),
                token_program_info.clone(),
            ],
            &[&[b"weiland_contract", &[bump_seed]]],
        )?;
        msg!("Creating contract account!");

        msg!("unpack_from_slice account! {:?}", account);
        // 初始化合约数据
        let mut contract = Contract::unpack_from_slice(account.data.borrow().as_ref()).unwrap();
        msg!("unpack_from_slice account!");
        contract.admin = admin.clone();
        contract.operators = vec![admin.clone()];
        contract.is_initialized = true;
        // 将数据打包并存储在账户数据中
        contract.pack_into_slice(&mut account.data.borrow_mut());
        msg!("Contract initialized with admin: {}", admin);

        Ok(())
    }

    //创建程序拥有token
    fn process_initialize_account(program_id: &Pubkey, accounts: &[AccountInfo]) -> ProgramResult
    {
        let accounts_iter = &mut accounts.iter();
        // 0. mint_authority_info 1. pay_token_mint_info 2. token_pool_account 3. device_info  4.  token_program_info 5. sy  6. rent_account
        let mint_authority_info = next_account_info(accounts_iter)?;
        let pay_token_mint_info = next_account_info(accounts_iter)?;
        let token_pool_account = next_account_info(accounts_iter)?;
        let device_info = next_account_info(accounts_iter)?;
        let token_program_info = next_account_info(accounts_iter)?;
        let system_program_info = next_account_info(accounts_iter)?;
        let rent_account = next_account_info(accounts_iter)?;
        let rent = &Rent::from_account_info(rent_account)?;
        msg!("token id {:?}", token_program_info.key);
        let (token_pool, token_pool_bump) = Pubkey::find_program_address(
            &[b"TOKEN_POOL".as_ref(), device_info.key.as_ref()],
            program_id,
        );
        require!(
            *token_pool_account.key == token_pool,
            AssetError::InvalidPoolAccount,
            "Invalid pool account"
        );
        msg!(
            "account len {:?}",
            token_pool_account.data.borrow().as_ref().len()
        );
        if token_pool_account.data.borrow().as_ref().len() != 0 {
            return Err(ProgramError::AccountAlreadyInitialized);
        }

        let lam = rent.minimum_balance(Account::LEN.try_into().unwrap());
        //创建池账户
        let create_account_tx = system_instruction::create_account(
            mint_authority_info.key,
            &token_pool,
            lam,
            Account::LEN.try_into().unwrap(),
            token_program_info.key,
        );
        invoke_signed(
            &create_account_tx,
            &[
                mint_authority_info.clone(),
                token_pool_account.clone(),
                system_program_info.clone(),
            ],
            &[&[
                b"TOKEN_POOL".as_ref(),
                device_info.key.as_ref(),
                &[token_pool_bump],
            ]],
        )?;

        msg!("token id {:?}", token_program_info.key);
        let init_instruct = spl_token::instruction::initialize_account3(
            token_program_info.key,
            &token_pool,
            pay_token_mint_info.key,
            program_id,
        )?;
        msg!("call init_instruct token_pool_account {:?} pay_token_mint_info {:?}  token_program_info.key {:?} program_id {:?}", token_pool_account.key, pay_token_mint_info.key, token_program_info.key, program_id);
        let mint = Mint::unpack_from_slice(&pay_token_mint_info.data.borrow()).unwrap();
        msg!("pay_token_mint_info {:?}", mint);
        invoke(
            &init_instruct,
            &[token_pool_account.clone(), pay_token_mint_info.clone()],
        )?;
        msg!("Creating token pool account!");
        let mut device = WeiLandDevice::unpack_from_slice(&device_info.data.borrow()).unwrap();
        require!(
            pay_token_mint_info.key == &device.swap_token,
            AssetError::InvalidPoolAccount,
            "Invalid pool account"
        );
        device.pool_token = token_pool;
        device.is_start = false;
        device.pack_into_slice(&mut device_info.data.borrow_mut());
        Ok(())
    }

    fn process_publish_device(
        program_id: &Pubkey,
        accounts: &[AccountInfo],
        publish_device: WeiLandDevice,
    ) -> ProgramResult
    {
        msg!("process_publish_device  {:?}", publish_device);
        // 0. authority 1. contract 2. device  3. system_program 4. rent
        let accounts_iter = &mut accounts.iter();
        let authority_info = next_account_info(accounts_iter)?;
        let contract_info = next_account_info(accounts_iter)?;
        let device_info = next_account_info(accounts_iter)?;
        let system_program_info = next_account_info(accounts_iter)?;
        let rent_account = next_account_info(accounts_iter)?;
        let rent = &Rent::from_account_info(rent_account)?;
        // Calculate the PDA that is the mint authority
        let (pda, bump_seed) =
            Pubkey::find_program_address(&[b"weiland", publish_device.device_key.as_ref()], program_id);

        let pda_lamports = rent.minimum_balance(WeiLandDevice::LEN);
        // Check the mint authority matches this PDA
        require!(
            *device_info.key == pda,
            ProgramError::IllegalOwner,
            "Invalid contract owner1 {:?}, {:?}",
            device_info.key,
            pda
        );

        let contract = Contract::unpack_from_slice(&contract_info.data.borrow()).unwrap();
        require!(
            contract_info.owner == program_id,
            AssetError::InvalidContractOwner,
            "Invalid contract owner2 {:?}, {:?}",
            contract_info.owner,
            program_id
        );

        require!(
            contract.operators.contains(&authority_info.key),
            ProgramError::IllegalOwner,
            "Invalid contract owner3"
        );

        //创建mint_authority账户
        if !WeiLandDevice::unpack_from_slice(&device_info.data.borrow()).is_err() {
            return Err(ProgramError::AccountAlreadyInitialized);
        }
        msg!("invoke create_account ");
        //创建pda账户
        let create_account_tx = system_instruction::create_account(
            authority_info.key,
            device_info.key,
            pda_lamports,
            WeiLandDevice::LEN.try_into().unwrap(),
            program_id,
        );
        msg!("Creating WeiLandDevice account!");
        invoke_signed(
            &create_account_tx,
            &[
                authority_info.clone(),
                device_info.clone(),
                system_program_info.clone(),
            ],
            &[&[b"weiland", publish_device.device_key.as_ref(), &[bump_seed]]],
        )?;
        let mut device =
            borsh1::try_from_slice_unchecked::<WeiLandDevice>(&device_info.data.borrow()).unwrap();

        msg!("pda: {:?}, init mint account", pda);
        device.is_initialized = true;
        device.is_start = false;
        device.authority = publish_device.authority;
        device.bump = bump_seed;
        device.total_supply = publish_device.total_supply;
        device.swap_token = publish_device.swap_token;
        device.interest_rate = publish_device.interest_rate;
        device.meta_data = publish_device.meta_data;
        device.device_key = publish_device.device_key;
        device.pack_into_slice(&mut device_info.data.borrow_mut());
        Ok(())
    }

    fn process_buy_to(program_id: &Pubkey, accounts: &[AccountInfo], amount: u64) -> ProgramResult {
        let accounts_iter = &mut accounts.iter();
        // 0. mint_authority_info 1. device_info 2. mint_info 3. share_info 4. token_pool_account 5. from_token_holder_info  6.token_program   7. system_program_info 8. rent_account
        let mint_authority_info = next_account_info(accounts_iter)?;
        let device_info = next_account_info(accounts_iter)?;
        let mint_info = next_account_info(accounts_iter)?;
        let share_info = next_account_info(accounts_iter)?;
        let token_pool_account = next_account_info(accounts_iter)?;
        let from_token_holder_info = next_account_info(accounts_iter)?;
        let token_program_info = next_account_info(accounts_iter)?;
        let system_program_info = next_account_info(accounts_iter)?;
        let rent_account = next_account_info(accounts_iter)?;
        let rent = &Rent::from_account_info(rent_account)?;

        let mut device_info_account =
            WeiLandDevice::unpack_from_slice(&device_info.data.borrow()).unwrap();
        msg!("device_info_account {:?}", device_info_account);
        let share_amount = amount
            .checked_div(device_info_account.interest_rate)
            .unwrap();
        require!(
            share_amount > 0
                && share_amount
                    <= (device_info_account.total_supply - device_info_account.current_supply),
            ProgramError::InvalidAccountData,
            "Invalid share amount {:?}",
            share_amount
        );
        //check user token amount
        let from_token = Account::unpack_from_slice(&from_token_holder_info.data.borrow()).unwrap();
        require!(
            from_token.amount >= amount,
            ProgramError::InsufficientFunds,
            "Insufficient funds {:?}",
            from_token.amount,
        );

        require!(
            from_token.mint == device_info_account.swap_token,
            AssetError::InvalidPayToken,
            "Invalid pay token {:?}, {:?}",
            from_token.mint,
            device_info_account.swap_token
        );
        require!(
            from_token.owner == *mint_authority_info.key,
            ProgramError::IllegalOwner,
            "Invalid pay token owner {:?}, {:?}",
            from_token.owner,
            mint_authority_info.key
        );
        //创建to_account_info的token账户
        require!(
            !device_info_account.is_start,
            AssetError::DeviceUnStart,
            "device had start  {:?}",
            device_info_account.is_start
        );

        let (holder_pda, holder_bump) = Pubkey::find_program_address(
            &[
                b"SHARE_HOLDER".as_ref(),
                mint_authority_info.key.as_ref(),
                device_info.key.as_ref(),
            ],
            program_id,
        );

        require!(
            *share_info.key == holder_pda,
            ProgramError::InvalidAccountData,
            "Invalid mint token {:?}, {:?}",
            mint_info.key,
            holder_pda
        );
        let diff_amount = amount
            .checked_div(device_info_account.interest_rate)
            .unwrap();
        if share_info.data.borrow().len() == 0 {
            //创建账户
            let create_account_tx = system_instruction::create_account(
                mint_authority_info.key,
                &holder_pda,
                rent.minimum_balance(Share::LEN.try_into().unwrap()),
                Share::LEN.try_into().unwrap(),
                program_id,
            );
            invoke_signed(
                &create_account_tx,
                &[
                    mint_authority_info.clone(),
                    share_info.clone(),
                    system_program_info.clone(),
                ],
                &[&[
                    b"SHARE_HOLDER".as_ref(),
                    mint_authority_info.key.as_ref(),
                    device_info.key.as_ref(),
                    &[holder_bump],
                ]],
            )?;
            let mut share = Share::unpack_from_slice(&share_info.data.borrow()).unwrap();
            share.authority = *mint_authority_info.key;
            share.amount = diff_amount;
            share.is_initialized = true;
            share.device = *device_info.key;
            share.pack_into_slice(&mut share_info.data.borrow_mut());
        } else {
            let mut share = Share::unpack_from_slice(&share_info.data.borrow()).unwrap();
            require!(share.authority == *mint_authority_info.key, ProgramError::IllegalOwner, "Invalid share owner");
            share.amount = share.amount.checked_add(diff_amount).unwrap();
            share.pack_into_slice(&mut share_info.data.borrow_mut());
        }
        //扣件token
        let transfer_tx = token_instruction::transfer(
            token_program_info.key,
            from_token_holder_info.key,
            &token_pool_account.key,
            mint_authority_info.key,
            &[&mint_authority_info.key],
            amount,
        )?;
        invoke(
            &transfer_tx,
            &[
                from_token_holder_info.clone(),
                token_pool_account.clone(),
                mint_authority_info.clone(),
                token_program_info.clone(),
            ],
        )?;
        device_info_account.current_supply += diff_amount;
        device_info_account.pack_into_slice(&mut device_info.data.borrow_mut());
        Ok(())
    }
}

#[cfg(test)]
#[cfg(feature = "test-bpf")]
mod test {
    use super::instruction::*;
    use solana_program::hash::Hash;
    use solana_program::system_program;
    use solana_sdk::transport::TransportError;
    use {
        super::*,
        assert_matches::*,
        solana_program::{
            self,
            instruction::{AccountMeta, Instruction},
        },
        solana_program_test::*,
        solana_sdk::{
            account::Account,
            pubkey::Pubkey,
            signature::{Keypair, Signer},
            transaction::Transaction,
        },
        spl_token::{
            self,
            state::{Account as TokenAccount, Mint},
        },
        std::str::FromStr,
    };

    #[tokio::test]
    async fn test_transaction() {
        let program_id = Pubkey::new_unique();
        let new_account = Keypair::new();

        let (pda, bump_seed) = Pubkey::find_program_address(&[b"TOKEN_MINT"], &program_id);

        let mut program_test = ProgramTest::new(
            "bpf_program_template",
            program_id,
            processor!(process_instruction),
        );
        program_test.add_account(
            new_account.pubkey(),
            Account {
                lamports: 100000,
                data: vec![0_u8; 10],
                owner: program_id.clone(),
                ..Account::default()
            },
        );
        let (mut banks_client, payer, recent_blockhash) = program_test.start().await;

        let rent = Pubkey::from_str("SysvarRent111111111111111111111111111111111").unwrap();
        let mut transaction = Transaction::new_with_payer(
            &[Instruction {
                program_id,
                accounts: vec![
                    AccountMeta::new(payer.pubkey(), false),
                    AccountMeta::new(pda, false),
                    AccountMeta::new(pda, false),
                    AccountMeta::new(spl_token::id(), false),
                    AccountMeta::new(solana_program::system_program::id(), false),
                    AccountMeta::new(rent, false),
                ],
                data: vec![0],
            }],
            Some(&payer.pubkey()),
        );
        transaction.sign(&[&payer], recent_blockhash);

        assert_matches!(banks_client.process_transaction(transaction).await, Ok(()));
        print!("{:?}", banks_client.get_account(pda).await.unwrap());
        let mint_account_option = banks_client.get_account(pda).await.unwrap();
        if let Some(mint_account) = mint_account_option {
            let mint = Mint::unpack(&mint_account.data).unwrap();
            assert_eq!(mint.mint_authority.unwrap(), pda);
            print!("{:?}", mint);
        }
    }

    #[tokio::test]
    async fn test_publish_device() {
        let (program_id, new_account, contract_pda, mut banks_client, payer, recent_blockhash) =
            initialize_contract().await;
        let rent = Pubkey::from_str("SysvarRent111111111111111111111111111111111").unwrap();
        let device_key = Pubkey::new_unique();
        let (pda, bump_seed) =
            Pubkey::find_program_address(&[b"weiland", device_key.as_ref()], &program_id);

        let (mint_token, holder_token) = create_token_and_mint_to(
            &mut banks_client,
            &payer,
            (10 ^ 9) * 10000000,
            recent_blockhash,
        )
        .await
        .unwrap();
        publish_device(
            program_id,
            &payer,
            contract_pda,
            &mut banks_client,
            recent_blockhash,
            rent,
            &pda,
            mint_token,
            device_key,
        )
        .await;
    }

    #[tokio::test]
    async fn test_start_mint() {
        let (program_id, new_account, contract_pda, mut banks_client, payer, recent_blockhash) =
            initialize_contract().await;
        let device_key = Pubkey::new_unique();
        let rent = Pubkey::from_str("SysvarRent111111111111111111111111111111111").unwrap();
        let (pda, bump_seed) =
            Pubkey::find_program_address(&[b"weiland", device_key.as_ref()], &program_id);
        let (mint_token, holder_token) = create_token_and_mint_to(
            &mut banks_client,
            &payer,
            (10 ^ 9) * 10000000,
            recent_blockhash,
        )
        .await
        .unwrap();

        publish_device(
            program_id,
            &payer,
            contract_pda,
            &mut banks_client,
            recent_blockhash,
            rent,
            &pda,
            mint_token,
            device_key,
        )
        .await;
        start_mint(
            &program_id,
            &payer,
            &mut banks_client,
            recent_blockhash,
            rent,
            &pda,
        )
        .await;
    }


    #[tokio::test]
    async fn test_claim_reward() {
        let (program_id, new_account, contract_pda, mut banks_client, payer, recent_blockhash) =
            initialize_contract().await;
        let rent = Pubkey::from_str("SysvarRent111111111111111111111111111111111").unwrap();
        let (device_pda, bump_seed) =
            Pubkey::find_program_address(&[b"weiland", new_account.pubkey().as_ref()], &program_id);

        //奖励池设置
        let (reword_pool_pda, bump_seed) =
            Pubkey::find_program_address(&[b"reword_pool"], &program_id);
        let (reword_pool_holder_pda, holder_bump_seed) =
            Pubkey::find_program_address(&[b"reword_pool", &reword_pool_pda.as_ref()], &program_id);
        /********奖励池token ****/
        let (reward_mint_account, holder) = create_token_and_mint_to(
            &mut banks_client,
            &payer,
            1000000000000000u64,
            recent_blockhash,
        )
        .await
        .expect("TODO: panic message");
        initialize_reward_pool(
            &mut banks_client,
            recent_blockhash,
            &program_id,
            &payer,
            reward_mint_account,
            holder,
            &reword_pool_pda,
            &reword_pool_holder_pda,
            1000000000000u64,
        )
        .await;
        /********奖励池token end ****/
        /*********购买token ********/
        let (mint_token, holder_token) = create_token_and_mint_to(
            &mut banks_client,
            &payer,
            (10 ^ 9) * 10000000,
            recent_blockhash,
        )
        .await
        .unwrap();
        /*********购买token end  ********/

        //发布设备
        publish_device(
            program_id,
            &payer,
            contract_pda,
            &mut banks_client,
            recent_blockhash,
            rent,
            &device_pda,
            mint_token,
            new_account.pubkey(),
        )
        .await;
        //购买份额
        let token_holder = create_token_holder_to(
            &mut banks_client,
            &new_account,
            &mint_token,
            recent_blockhash,
        )
        .await
        .unwrap();
        println!("{:?}, owner :{:?}", holder_token, payer.pubkey());
        transfer_spl_token(
            &mut banks_client,
            recent_blockhash,
            &payer,
            holder_token,
            mint_token,
            token_holder,
            (10 ^ 9) * 100000,
        )
        .await;
        let (token_pool, token_pool_bump) = Pubkey::find_program_address(
            &[b"TOKEN_POOL".as_ref(), &device_pda.as_ref()],
            &program_id,
        );
        let (share_info, holder_bump) = Pubkey::find_program_address(
            &[
                b"SHARE_HOLDER".as_ref(),
                new_account.pubkey().as_ref(),
                device_pda.as_ref(),
            ],
            &program_id,
        );
        buy_share(
            &program_id,
            &new_account,
            &mut banks_client,
            recent_blockhash,
            rent,
            &device_pda,
            mint_token,
            token_holder,
            &token_pool,
            &share_info,
            1000,
        )
        .await;
        //开始挖矿
        start_mint(
            &program_id,
            &payer,
            &mut banks_client,
            recent_blockhash,
            rent,
            &device_pda,
        )
        .await;
        add_operator(
            program_id,
            &new_account,
            contract_pda,
            &mut banks_client,
            &payer,
            recent_blockhash,
        )
        .await;

        let node_key=  add_node(&program_id, contract_pda, &mut banks_client, &payer, recent_blockhash, rent, &new_account.pubkey()).await;
        //上传奖励
        upload_reward(
            &program_id,
            &new_account,
            &mut banks_client,
            recent_blockhash,
            rent,
            &device_pda,
            &new_account.pubkey(),
            &node_key,
            &reword_pool_pda,
            1000,
        )
            .await;

        let reward_receive = create_token_holder_to(
            &mut banks_client,
            &new_account,
            &reward_mint_account,
            recent_blockhash,
        )
        .await
        .unwrap();
        claim_reward(
            &program_id,
            &new_account,
            &mut banks_client,
            recent_blockhash,
            rent,
            &device_pda,
            &new_account.pubkey(),
            &share_info,
            100,
        )
        .await;
    }

    #[tokio::test]
    async fn test_withdraw_reward() {
        let (program_id, new_account, contract_pda, mut banks_client, payer, recent_blockhash) =
            initialize_contract().await;
        let rent = Pubkey::from_str("SysvarRent111111111111111111111111111111111").unwrap();
        let (device_pda, bump_seed) =
            Pubkey::find_program_address(&[b"weiland", new_account.pubkey().as_ref()], &program_id);

        //奖励池设置
        let (reword_pool_pda, bump_seed) =
            Pubkey::find_program_address(&[b"reword_pool"], &program_id);
        let (reword_pool_holder_pda, holder_bump_seed) =
            Pubkey::find_program_address(&[b"reword_pool", &reword_pool_pda.as_ref()], &program_id);
        /********奖励池token ****/
        let (reward_mint_account, holder) = create_token_and_mint_to(
            &mut banks_client,
            &payer,
            1000000000000000u64,
            recent_blockhash,
        )
        .await
        .expect("TODO: panic message");
        initialize_reward_pool(
            &mut banks_client,
            recent_blockhash,
            &program_id,
            &payer,
            reward_mint_account,
            holder,
            &reword_pool_pda,
            &reword_pool_holder_pda,
            1000000000000u64,
        )
        .await;
        /********奖励池token end ****/
        /*********购买token ********/
        let (mint_token, holder_token) = create_token_and_mint_to(
            &mut banks_client,
            &payer,
            (10 ^ 9) * 10000000,
            recent_blockhash,
        )
        .await
        .unwrap();
        /*********购买token end  ********/

        //发布设备
        publish_device(
            program_id,
            &payer,
            contract_pda,
            &mut banks_client,
            recent_blockhash,
            rent,
            &device_pda,
            mint_token,
            new_account.pubkey(),
        )
        .await;
        //购买份额
        let token_holder = create_token_holder_to(
            &mut banks_client,
            &new_account,
            &mint_token,
            recent_blockhash,
        )
        .await
        .unwrap();
        println!("{:?}, owner :{:?}", holder_token, payer.pubkey());
        transfer_spl_token(
            &mut banks_client,
            recent_blockhash,
            &payer,
            holder_token,
            mint_token,
            token_holder,
            (10 ^ 9) * 100000,
        )
        .await;
        let (token_pool, token_pool_bump) = Pubkey::find_program_address(
            &[b"TOKEN_POOL".as_ref(), &device_pda.as_ref()],
            &program_id,
        );
        let (share_info, holder_bump) = Pubkey::find_program_address(
            &[
                b"SHARE_HOLDER".as_ref(),
                new_account.pubkey().as_ref(),
                device_pda.as_ref(),
            ],
            &program_id,
        );
        buy_share(
            &program_id,
            &new_account,
            &mut banks_client,
            recent_blockhash,
            rent,
            &device_pda,
            mint_token,
            token_holder,
            &token_pool,
            &share_info,
            10000,
        )
        .await;
        //开始挖矿
        start_mint(
            &program_id,
            &payer,
            &mut banks_client,
            recent_blockhash,
            rent,
            &device_pda,
        )
        .await;
        add_operator(
            program_id,
            &new_account,
            contract_pda,
            &mut banks_client,
            &payer,
            recent_blockhash,
        )
        .await;

        let node_key=  add_node(&program_id, contract_pda, &mut banks_client, &payer, recent_blockhash, rent, &new_account.pubkey()).await;
        //上传奖励
        upload_reward(
            &program_id,
            &new_account,
            &mut banks_client,
            recent_blockhash,
            rent,
            &device_pda,
            &new_account.pubkey(),
            &node_key,
            &reword_pool_pda,
            1000,
        )
            .await;

        let reward_receive = create_token_holder_to(
            &mut banks_client,
            &new_account,
            &reward_mint_account,
            recent_blockhash,
        )
        .await
        .unwrap();
        claim_reward(
            &program_id,
            &new_account,
            &mut banks_client,
            recent_blockhash,
            rent,
            &device_pda,
            &new_account.pubkey(),
            &share_info,
            100,
        )
        .await;

        withdraw_reward(
            &program_id,
            &new_account,
            &mut banks_client,
            recent_blockhash,
            rent,
            &share_info,
            &reword_pool_pda,
            &reword_pool_holder_pda,
            &reward_mint_account,
            &reward_receive,
            5,
        )
        .await;
    }

    async fn withdraw_reward(
        program_id: &Pubkey,
        payer: &Keypair,
        banks_client: &mut BanksClient,
        recent_blockhash: Hash,
        rent: Pubkey,
        share_info: &Pubkey,
        reword_pool_pda: &Pubkey,
        reword_pool_holder_pda: &Pubkey,
        reward_mint_account: &Pubkey,
        reward_receive: &Pubkey,
        amount: u64,
    ) {
        let reward_pool_instruction = EngageInstruction::WithdrawReward { amount };
        let mut buff = vec![0u8; 9];
        let instr = reward_pool_instruction.pack(&mut buff);
        if let Err(error) = instr {
            print!("{:?}", error);
        }
        //0. admin_account 1. share_info 2. reward_pool_info 3. token_holder_info 4. user_token_holder_info 5. mint_info 6. token_program_info
        let reward_pool_instruction = Instruction {
            program_id: *program_id,
            accounts: vec![
                AccountMeta::new(payer.pubkey(), false),
                AccountMeta::new(share_info.clone(), false),
                AccountMeta::new(reword_pool_pda.clone(), false),
                AccountMeta::new(reword_pool_holder_pda.clone(), false),
                AccountMeta::new(reward_receive.clone(), false),
                AccountMeta::new(reward_mint_account.clone(), false),
                AccountMeta::new(spl_token::id(), false),
            ],
            data: buff,
        };
        let tx = Transaction::new_signed_with_payer(
            &[reward_pool_instruction],
            Some(&payer.pubkey()),
            &[&payer],
            recent_blockhash,
        );
        assert_matches!(banks_client.process_transaction(tx).await, Ok(()));
        let share_info_data = banks_client
            .get_account(share_info.clone())
            .await
            .unwrap()
            .unwrap();
        let share_info_account = Share::unpack_from_slice(&share_info_data.data).unwrap();
        println!("reward {:?}", share_info_account);
        //查询账号信息
        let reward_receive_data = banks_client
            .get_account(reward_receive.clone())
            .await
            .unwrap()
            .unwrap();
        let reward_receive_account =
            TokenAccount::unpack_from_slice(&reward_receive_data.data).unwrap();
        println!("receive {:?}", reward_receive_account);
    }
    async fn claim_reward(
        program_id: &Pubkey,
        payer: &Keypair,
        banks_client: &mut BanksClient,
        recent_blockhash: Hash,
        rent: Pubkey,
        device_pda: &Pubkey,
        device_key: &Pubkey,
        share_info: &Pubkey,
        amount: u64,
    )
    {
        ///0. admin_account 1. device_info 2. share_info 3.reward_receive_account
        let claim_tx = EngageInstruction::ClaimReward { amount };
        let mut buff = vec![0u8; 9];
        let instr = claim_tx.pack(&mut buff);
        if let Err(error) = instr {
            print!("{:?}", error);
        }
        let claim_instruction = Instruction {
            program_id: *program_id,
            accounts: vec![
                AccountMeta::new(payer.pubkey(), false),
                AccountMeta::new(device_pda.clone(), false),
                AccountMeta::new(share_info.clone(), false),
            ],
            data: buff,
        };
        let tx = Transaction::new_signed_with_payer(
            &[claim_instruction],
            Some(&payer.pubkey()),
            &[&payer],
            recent_blockhash,
        );
        assert_matches!(banks_client.process_transaction(tx).await, Ok(()));
        let share_info = banks_client
            .get_account(share_info.clone())
            .await
            .unwrap()
            .unwrap();
        let share_info_account = Share::unpack_from_slice(&share_info.data).unwrap();
        println!("reward {:?}", share_info_account);
    }
    #[tokio::test]
    async fn test_uploda_rewaord() {
        let (program_id, new_account, contract_pda, mut banks_client, payer, recent_blockhash) =
            initialize_contract().await;
        let rent = Pubkey::from_str("SysvarRent111111111111111111111111111111111").unwrap();
        let device_key = Pubkey::new_unique();
        let (device_pda, bump_seed) =
            Pubkey::find_program_address(&[b"weiland", device_key.as_ref()], &program_id);

        //奖励池设置
        let (reword_pool_pda, bump_seed) =
            Pubkey::find_program_address(&[b"reword_pool"], &program_id);
        let (reword_pool_holder_pda, holder_bump_seed) =
            Pubkey::find_program_address(&[b"reword_pool", &reword_pool_pda.as_ref()], &program_id);

        let (mint_account, holder) = create_token_and_mint_to(
            &mut banks_client,
            &payer,
            1000000000000000u64,
            recent_blockhash,
        )
        .await
        .expect("TODO: panic message");
        initialize_reward_pool(
            &mut banks_client,
            recent_blockhash,
            &program_id,
            &payer,
            mint_account,
            holder,
            &reword_pool_pda,
            &reword_pool_holder_pda,
            1000000000000u64,
        )
        .await;

        let (mint_token, holder_token) = create_token_and_mint_to(
            &mut banks_client,
            &payer,
            (10 ^ 9) * 10000000,
            recent_blockhash,
        )
        .await
        .unwrap();

        //发布设备
        publish_device(
            program_id,
            &payer,
            contract_pda,
            &mut banks_client,
            recent_blockhash,
            rent,
            &device_pda,
            mint_token,
            device_key,
        )
        .await;
        //购买份额
        let token_holder = create_token_holder_to(
            &mut banks_client,
            &new_account,
            &mint_token,
            recent_blockhash,
        )
        .await
        .unwrap();
        println!("{:?}, owner :{:?}", holder_token, payer.pubkey());
        transfer_spl_token(
            &mut banks_client,
            recent_blockhash,
            &payer,
            holder_token,
            mint_token,
            token_holder,
            (10 ^ 9) * 100000,
        )
        .await;
        let (token_pool, token_pool_bump) = Pubkey::find_program_address(
            &[b"TOKEN_POOL".as_ref(), &device_pda.as_ref()],
            &program_id,
        );
        let (share_info, holder_bump) = Pubkey::find_program_address(
            &[
                b"SHARE_HOLDER".as_ref(),
                new_account.pubkey().as_ref(),
                device_pda.as_ref(),
            ],
            &program_id,
        );
        buy_share(
            &program_id,
            &new_account,
            &mut banks_client,
            recent_blockhash,
            rent,
            &device_pda,
            mint_token,
            token_holder,
            &token_pool,
            &share_info,
            1000,
        )
        .await;
        //开始挖矿
        start_mint(
            &program_id,
            &payer,
            &mut banks_client,
            recent_blockhash,
            rent,
            &device_pda,
        )
        .await;
        add_operator(
            program_id,
            &new_account,
            contract_pda,
            &mut banks_client,
            &payer,
            recent_blockhash,
        )
        .await;

     let node_key=  add_node(&program_id, contract_pda, &mut banks_client, &payer, recent_blockhash, rent, &new_account.pubkey()).await;
        //上传奖励
        upload_reward(
            &program_id,
            &new_account,
            &mut banks_client,
            recent_blockhash,
            rent,
            &device_pda,
            &device_key,
            &node_key,
            &reword_pool_pda,
            1000,
        )
        .await;
    }

    async fn upload_reward(
        program_id: &Pubkey,
        payer: &Keypair,
        banks_client: &mut BanksClient,
        recent_blockhash: Hash,
        rent: Pubkey,
        device_pda: &Pubkey,
        device_key: &Pubkey,
        node_key: &Pubkey,
        reword_pool_pda: &Pubkey,
        amount: u64,
    ) {
        let reward_pool_instruction = EngageInstruction::UploadReward { amount };
        let mut buff = vec![0u8; 9];
        let instr = reward_pool_instruction.pack(&mut buff);
        if let Err(error) = instr {
            print!("{:?}", error);
        }
        println!("player account {:?}", payer.pubkey());
        //0. admin_account 1. node_account  2. device_info 3. reward_pool_account
        let up_reword_instruction = Instruction {
            program_id: *program_id,
            accounts: vec![
                AccountMeta::new(payer.pubkey(), false),
                AccountMeta::new(node_key.clone(), false),
                AccountMeta::new(device_pda.clone(), false),
                AccountMeta::new(reword_pool_pda.clone(), false),
            ],
            data: buff,
        };
        //0. admin_account 1. contract_account 2. mint_account 3. device_info 4. reward_pool_account
        let tx = Transaction::new_signed_with_payer(
            &[up_reword_instruction.clone(), up_reword_instruction],
            Some(&payer.pubkey()),
            &[&payer],
            recent_blockhash,
        );
        assert_matches!(banks_client.process_transaction(tx).await, Ok(()));
        let device_data = banks_client
            .get_account(device_pda.clone())
            .await
            .unwrap()
            .unwrap();
        let device = WeiLandDevice::unpack(&device_data.data).unwrap();
        println!("after upload reward device {:?}", device);
    }

    async fn start_mint(
        program_id: &Pubkey,
        payer: &Keypair,
        banks_client: &mut BanksClient,
        recent_blockhash: Hash,
        rent: Pubkey,
        pda: &Pubkey,
    ) {
        let mut buff = vec![0u8; 9];
        let buy_instr = EngageInstruction::StartMint;
        let instr = buy_instr.pack(&mut buff);
        if let Err(error) = instr {
            print!("{:?}", error);
        }

        let tx = Transaction::new_signed_with_payer(
            &[Instruction {
                program_id: *program_id,
                accounts: vec![
                    AccountMeta::new(payer.pubkey(), false),
                    AccountMeta::new(pda.clone(), false),
                ],
                data: buff,
            }],
            Some(&payer.pubkey()),
            &[&payer],
            recent_blockhash,
        );

        assert_matches!(banks_client.process_transaction(tx).await, Ok(()));
        let device_data = banks_client
            .get_account(pda.clone())
            .await
            .unwrap()
            .unwrap();
        let device = WeiLandDevice::unpack(&device_data.data).unwrap();
        assert_eq!(device.is_start, true);
    }
    #[tokio::test]
    async fn test_buy_dividend() {
        let (program_id, new_account, contract_pda, mut banks_client, payer, recent_blockhash) =
            initialize_contract().await;
        let rent = Pubkey::from_str("SysvarRent111111111111111111111111111111111").unwrap();
        let (pda, bump_seed) =
            Pubkey::find_program_address(&[b"weiland", payer.pubkey().as_ref()], &program_id);

        let (mint_account, token_account) = create_token_and_mint_to(
            &mut banks_client,
            &payer,
            (10 ^ 9) * 100000000,
            recent_blockhash,
        )
        .await
        .unwrap();
        let device_key = Pubkey::new_unique();
        publish_device(
            program_id,
            &payer,
            contract_pda,
            &mut banks_client,
            recent_blockhash,
            rent,
            &pda,
            mint_account,
            device_key,
        )
        .await;
        let mint_data = banks_client
            .get_account(mint_account)
            .await
            .unwrap()
            .unwrap();
        let mint = Mint::unpack(&mint_data.data).unwrap();
        println!("{:?}", mint);

        let token_holder = create_token_holder_to(
            &mut banks_client,
            &new_account,
            &mint_account,
            recent_blockhash,
        )
        .await
        .unwrap();

        println!("{:?}, owner :{:?}", token_account, payer.pubkey());
        transfer_spl_token(
            &mut banks_client,
            recent_blockhash,
            &payer,
            token_account,
            mint_account,
            token_holder,
            (10 ^ 9) * 100000,
        )
        .await;

        let (token_pool, token_pool_bump) =
            Pubkey::find_program_address(&[b"TOKEN_POOL".as_ref(), &pda.as_ref()], &program_id);
        let (share_info, holder_bump) = Pubkey::find_program_address(
            &[
                b"SHARE_HOLDER".as_ref(),
                new_account.pubkey().as_ref(),
                pda.as_ref(),
            ],
            &program_id,
        );
        buy_share(
            &program_id,
            &new_account,
            &mut banks_client,
            recent_blockhash,
            rent,
            &pda,
            mint_account,
            token_holder,
            &token_pool,
            &share_info,
            1000,
        )
        .await;
    }

    async fn buy_share(
        program_id: &Pubkey,
        new_account: &Keypair,
        banks_client: &mut BanksClient,
        recent_blockhash: Hash,
        rent: Pubkey,
        pda: &Pubkey,
        mint_token: Pubkey,
        token_holder: Pubkey,
        token_pool: &Pubkey,
        share_info: &Pubkey,
        amount: u64,
    )
    {
        // let (token_pool, token_pool_bump) = Pubkey::find_program_address(&[b"TOKEN_POOL".as_ref(), &pda.as_ref()], &program_id);
        // let (share_info, holder_bump) = Pubkey::find_program_address(&[b"SHARE_HOLDER".as_ref(), new_account.pubkey().as_ref(), pda.as_ref()], &program_id);
        let mut buff = vec![0u8; 9];
        let buy_instr = EngageInstruction::MintTo { amount };
        let instr = buy_instr.pack(&mut buff);
        if let Err(error) = instr {
            print!("{:?}", error);
        }

        // 0. mint_authority_info 1. device_info 2. mint_info 3. share_info 4. token_pool_account 5. from_token_holder_info  6.token_program   7. system_program_info 8. rent_account
        let buy_instruction = Instruction {
            program_id: *program_id,
            accounts: vec![
                AccountMeta::new(new_account.pubkey(), false),
                AccountMeta::new(pda.clone(), false),
                AccountMeta::new(mint_token, false),
                AccountMeta::new(share_info.clone(), false),
                AccountMeta::new(token_pool.clone(), false),
                AccountMeta::new(token_holder, false),
                AccountMeta::new(spl_token::id(), false),
                AccountMeta::new(system_program::id(), false),
                AccountMeta::new(rent, false),
            ],
            data: buff,
        };

        let mut transaction =
            Transaction::new_with_payer(&[buy_instruction], Some(&new_account.pubkey()));
        transaction.sign(&[&new_account], recent_blockhash);

        assert_matches!(banks_client.process_transaction(transaction).await, Ok(()));
        println!("user {:?}", new_account.pubkey());
        let token_data = banks_client
            .get_account(token_pool.clone())
            .await
            .unwrap()
            .unwrap();
        let token_pool = TokenAccount::unpack(&token_data.data).unwrap();
        println!("{:?}", token_pool);
        let share_info_data = banks_client
            .get_account(share_info.clone())
            .await
            .unwrap()
            .unwrap();
        let share_info_pool = Share::unpack_from_slice(&share_info_data.data).unwrap();
        println!("{:?}", share_info_pool);
        let device_info_data = banks_client
            .get_account(pda.clone())
            .await
            .unwrap()
            .unwrap();
        let device_info_obj = WeiLandDevice::unpack_from_slice(&device_info_data.data).unwrap();
        println!("device info {:?}", device_info_obj);
    }

    async fn publish_device(
        program_id: Pubkey,
        payer: &Keypair,
        contract_pda: Pubkey,
        banks_client: &mut BanksClient,
        recent_blockhash: Hash,
        rent: Pubkey,
        pda: &Pubkey,
        mint_token: Pubkey,
        device_key: Pubkey,
    )
    {
        let publish_device_instruction = EngageInstruction::PublishDevice {
            authority: payer.pubkey(),
            total_supply: 10000,
            swap_token: mint_token,
            device_key,
            interest_rate: 10,
            meta_data: "test".to_string(),
        };

        let (token_pool, token_pool_bump) =
            Pubkey::find_program_address(&[b"TOKEN_POOL".as_ref(), pda.as_ref()], &program_id);
        let mut buff = vec![0u8; 121];
        let instr = publish_device_instruction.pack(&mut buff);
        if let Err(error) = instr {
            print!("{:?}", error);
        }
        println!(
            "token id {:?} token_pool {:?}  mint_token {:?}",
            spl_token::id(),
            token_pool,
            mint_token
        );
        // 0. mint_authority_info 1. pay_token_mint_info 2. token_pool_account 3. device_info  4.  token_program_info 5. sy  6. rent_account

        let init_mint_instr = Instruction {
            program_id,
            accounts: vec![
                AccountMeta::new(payer.pubkey(), false),
                AccountMeta::new(mint_token, false),
                AccountMeta::new(token_pool, false),
                AccountMeta::new(pda.clone(), false),
                AccountMeta::new(spl_token::id(), false),
                AccountMeta::new(system_program::id(), false),
                AccountMeta::new(rent, false),
            ],
            data: vec![0],
        };
        // 0. authority 1. contract 2. device  3. system_program 4. rent
        let accounts = vec![
            AccountMeta::new(payer.pubkey(), false),
            AccountMeta::new(contract_pda, false),
            AccountMeta::new(pda.clone(), false),
            AccountMeta::new(system_program::id(), false),
            AccountMeta::new(rent, false),
        ];
        let push_instruction = Instruction::new_with_bytes(program_id, buff.as_ref(), accounts);

        let mut push_transaction = Transaction::new_with_payer(&[push_instruction], Some(&payer.pubkey()));
        push_transaction.sign(&[&payer], recent_blockhash);

        assert_matches!(banks_client.process_transaction(push_transaction).await, Ok(()));

        let mut transaction =
            Transaction::new_with_payer(&[init_mint_instr], Some(&payer.pubkey()));
        transaction.sign(&[&payer], recent_blockhash);

        assert_matches!(banks_client.process_transaction(transaction).await, Ok(()));
    }

    async fn create_spl_token_transfer_to_2(
        banks_client: &mut BanksClient,
        payer: &Keypair,
        amount: u64,
        recent_blockhash: Hash,
    ) -> Result<(), TransportError> {
        let mint = Pubkey::new_unique();
        let mint_tx =
            token_instruction::initialize_mint2(&spl_token::id(), &mint, &payer.pubkey(), None, 9)
                .unwrap();
        let mut transaction = Transaction::new_with_payer(&[mint_tx], Some(&payer.pubkey()));
        transaction.sign(&[&payer], recent_blockhash);
        assert_matches!(banks_client.process_transaction(transaction).await, Ok(()));
        Ok(())
    }

    async fn create_spl_token_transfer_to(
        banks_client: &mut BanksClient,
        payer: &Keypair,
        amount: u64,
        recent_blockhash: Hash,
    ) -> Result<(), TransportError> {
        let spl_token_mint = Keypair::new();

        let spl_token_holder = Keypair::new();

        //创建mint_token账户
        let (pda, bump) = Pubkey::find_program_address(
            &[b"TOKEN_MINT", payer.pubkey().to_bytes().as_ref()],
            &system_program::id(),
        );

        let lamports_to_send = 1_000_0000;
        let create_account_instruction = system_instruction::create_account(
            &payer.pubkey(),
            &spl_token_mint.pubkey(),
            lamports_to_send,
            Mint::LEN as u64,
            &spl_token::id(),
        );
        let create_holder_account_instruction = system_instruction::create_account(
            &payer.pubkey(),
            &spl_token_holder.pubkey(),
            lamports_to_send,
            TokenAccount::LEN as u64,
            &spl_token::id(),
        );
        let mut transaction = Transaction::new_with_payer(
            &[
                create_account_instruction,
                create_holder_account_instruction,
            ],
            Some(&payer.pubkey()),
        );
        transaction.sign(
            &[&payer, &spl_token_mint, &spl_token_holder],
            recent_blockhash,
        );
        assert_matches!(banks_client.process_transaction(transaction).await, Ok(()));

        let mint_account = banks_client
            .get_account(spl_token_mint.pubkey())
            .await
            .unwrap()
            .unwrap();
        println!("{:?}", mint_account);

        //初始化mint_token账户
        let init_mint_instruction = token_instruction::initialize_mint2(
            &spl_token::id(),
            &spl_token_mint.pubkey(),
            &payer.pubkey(),
            Some(&payer.pubkey()),
            9,
        )
        .unwrap();
        let mut transaction =
            Transaction::new_with_payer(&[init_mint_instruction], Some(&payer.pubkey()));
        transaction.sign(&[&payer], recent_blockhash);
        assert_matches!(banks_client.process_transaction(transaction).await, Ok(()));
        let mint_account = banks_client
            .get_account(spl_token_mint.pubkey())
            .await
            .unwrap()
            .unwrap();
        println!("{:?}", mint_account);
        let mint = Mint::unpack_from_slice(&mint_account.data).unwrap();
        println!("{:?}", mint);

        //创建token账户

        let holder = token_instruction::initialize_account3(
            &spl_token::id(),
            &spl_token_holder.pubkey(),
            &spl_token_mint.pubkey(),
            &payer.pubkey(),
        )
        .unwrap();

        let mint_to = token_instruction::mint_to(
            &spl_token::id(),
            &spl_token_mint.pubkey(),
            &spl_token_holder.pubkey(),
            &payer.pubkey(),
            &[&payer.pubkey()],
            amount,
        )
        .unwrap();

        let mut transaction =
            Transaction::new_with_payer(&[holder, mint_to], Some(&payer.pubkey()));
        transaction.sign(&[&payer], recent_blockhash);
        assert_matches!(banks_client.process_transaction(transaction).await, Ok(()));
        let account = banks_client
            .get_account(spl_token_holder.pubkey())
            .await
            .unwrap()
            .unwrap();
        println!("{:?}", account);
        let token_account = TokenAccount::unpack(&account.data).unwrap();

        println!("{:?}, owner :{:?}", token_account, payer.pubkey());
        Ok(())
    }

    async fn create_token_and_mint_to(
        banks_client: &mut BanksClient,
        payer: &Keypair,
        amount: u64,
        recent_blockhash: Hash,
    ) -> Result<(Pubkey, Pubkey), TransportError> {
        let spl_token_mint = Keypair::new();

        let spl_token_holder = Keypair::new();

        //创建mint_token账户
        let (pda, bump) = Pubkey::find_program_address(
            &[b"TOKEN_MINT", payer.pubkey().to_bytes().as_ref()],
            &system_program::id(),
        );

        let lamports_to_send = 1_000_0000;
        let create_account_instruction = system_instruction::create_account(
            &payer.pubkey(),
            &spl_token_mint.pubkey(),
            lamports_to_send,
            Mint::LEN as u64,
            &spl_token::id(),
        );
        let create_holder_account_instruction = system_instruction::create_account(
            &payer.pubkey(),
            &spl_token_holder.pubkey(),
            lamports_to_send,
            TokenAccount::LEN as u64,
            &spl_token::id(),
        );

        //初始化mint_token账户
        let init_mint_instruction = token_instruction::initialize_mint2(
            &spl_token::id(),
            &spl_token_mint.pubkey(),
            &payer.pubkey(),
            Some(&payer.pubkey()),
            9,
        )
        .unwrap();

        let holder = token_instruction::initialize_account3(
            &spl_token::id(),
            &spl_token_holder.pubkey(),
            &spl_token_mint.pubkey(),
            &payer.pubkey(),
        )
        .unwrap();

        let mint_to = token_instruction::mint_to(
            &spl_token::id(),
            &spl_token_mint.pubkey(),
            &spl_token_holder.pubkey(),
            &payer.pubkey(),
            &[&payer.pubkey()],
            amount,
        )
        .unwrap();

        let mut transaction = Transaction::new_with_payer(
            &[
                create_account_instruction,
                create_holder_account_instruction,
                init_mint_instruction,
                holder,
                mint_to,
            ],
            Some(&payer.pubkey()),
        );
        transaction.sign(
            &[&payer, &spl_token_mint, &spl_token_holder],
            recent_blockhash,
        );
        assert_matches!(banks_client.process_transaction(transaction).await, Ok(()));
        Ok((spl_token_mint.pubkey(), spl_token_holder.pubkey()))
    }


    #[tokio::test]
    async fn test_transfer(){
        let (program_id, new_account, contract_pda, mut banks_client, payer, recent_blockhash) =
            initialize_contract().await;
        let rent = Pubkey::from_str("SysvarRent111111111111111111111111111111111").unwrap();
        let device_key = Pubkey::new_unique();
        let (pda, bump_seed) =
            Pubkey::find_program_address(&[b"weiland", device_key.as_ref()], &program_id);

        let (mint_account, token_account) = create_token_and_mint_to(
            &mut banks_client,
            &payer,
            (10 ^ 9) * 100000000,
            recent_blockhash,
        )
            .await
            .unwrap();

        publish_device(
            program_id,
            &payer,
            contract_pda,
            &mut banks_client,
            recent_blockhash,
            rent,
            &pda,
            mint_account,
            device_key,
        )
            .await;
        let mint_data = banks_client
            .get_account(mint_account)
            .await
            .unwrap()
            .unwrap();
        let mint = Mint::unpack(&mint_data.data).unwrap();
        println!("{:?}", mint);

        let token_holder = create_token_holder_to(
            &mut banks_client,
            &new_account,
            &mint_account,
            recent_blockhash,
        )
            .await
            .unwrap();

        println!("{:?}, owner :{:?}", token_account, payer.pubkey());
        transfer_spl_token(
            &mut banks_client,
            recent_blockhash,
            &payer,
            token_account,
            mint_account,
            token_holder,
            (10 ^ 9) * 100000,
        )
            .await;

        let (token_pool, token_pool_bump) =
            Pubkey::find_program_address(&[b"TOKEN_POOL".as_ref(), &pda.as_ref()], &program_id);
        let (share_info, holder_bump) = Pubkey::find_program_address(
            &[
                b"SHARE_HOLDER".as_ref(),
                new_account.pubkey().as_ref(),
                pda.as_ref(),
            ],
            &program_id,
        );
        buy_share(
            &program_id,
            &new_account,
            &mut banks_client,
            recent_blockhash,
            rent,
            &pda,
            mint_account,
            token_holder,
            &token_pool,
            &share_info,
            1000,
        )
            .await;

        transfer_share(
            &program_id,
            &new_account,
            &mut banks_client,
            recent_blockhash,
            rent,
            &payer,
            &share_info,

        )
            .await;

    }

    async fn transfer_share( program_id: &Pubkey,
                             from: &Keypair,
                             banks_client: &mut BanksClient,
                             recent_blockhash: Hash,
                             rent: Pubkey,
                              to:&Keypair,
                               share_info:&Pubkey)
    {
        let mut buff = vec![0u8; 1];
        let buy_instr = EngageInstruction::TransferShare;
        let instr = buy_instr.pack(&mut buff);
        if let Err(error) = instr {
            print!("{:?}", error);
        }
        let transfer_instruction = Instruction {
            program_id: *program_id,
            accounts: vec![
                AccountMeta::new(from.pubkey(), false),
                AccountMeta::new(to.pubkey(), false),
                AccountMeta::new(share_info.clone(), false),
            ],
            data: buff,
        };
        let tx = Transaction::new_signed_with_payer(
            &[transfer_instruction],
            Some(&from.pubkey()),
            &[from],
            recent_blockhash,
        );
        assert_matches!(banks_client.process_transaction(tx).await, Ok(()));
        let share_info = banks_client
            .get_account(share_info.clone())
            .await
            .unwrap()
            .unwrap();
        let share_info_account = Share::unpack_from_slice(&share_info.data).unwrap();
        assert_eq!(share_info_account.authority, to.pubkey());
        println!("share_info_account {:?}", share_info_account);

    }


    #[tokio::test]
    async fn test_mint_token() {
        let program_id = Pubkey::new_unique();
        let new_account = Keypair::new();
        let (pda, bump_seed) = Pubkey::find_program_address(&[b"weiland_contract"], &program_id);
        let mut program_test = ProgramTest::new(
            "bpf_program_template",
            program_id,
            processor!(process_instruction),
        );
        program_test.add_account(
            new_account.pubkey(),
            Account {
                lamports: 100000,
                data: vec![0_u8; 10],
                owner: program_id.clone(),
                ..Account::default()
            },
        );

        let (mut banks_client, payer, recent_blockhash) = program_test.start().await;
        create_spl_token_transfer_to(&mut banks_client, &payer, 100000000u64, recent_blockhash)
            .await
            .expect("TODO: panic message");
    }

    #[tokio::test]
    async fn test_transfer_token() {
        let program_id = Pubkey::new_unique();
        let new_account = Keypair::new();

        let (pda, bump_seed) = Pubkey::find_program_address(&[b"weiland_contract"], &program_id);
        let mut program_test = ProgramTest::new(
            "bpf_program_template",
            program_id,
            processor!(process_instruction),
        );
        program_test.add_account(
            new_account.pubkey(),
            Account {
                lamports: 100000000000,
                data: vec![0_u8; 0],
                owner: system_program::id(),
                executable: false,
                ..Account::default()
            },
        );

        let (mut banks_client, payer, recent_blockhash) = program_test.start().await;
        let mut rent = banks_client.get_rent().await.unwrap();

        let pay_account = banks_client
            .get_account(payer.pubkey())
            .await
            .unwrap()
            .unwrap();
        println!("sol account{:?}", pay_account);

        let (mint_account, token_account) = create_token_and_mint_to(
            &mut banks_client,
            &payer,
            1000000000000000u64,
            recent_blockhash,
        )
        .await
        .unwrap();
        let token_holder = create_token_holder_to(
            &mut banks_client,
            &new_account,
            &mint_account,
            recent_blockhash,
        )
        .await
        .unwrap();

        println!("{:?}, owner :{:?}", token_account, payer.pubkey());
        transfer_spl_token(
            &mut banks_client,
            recent_blockhash,
            &payer,
            token_account,
            mint_account,
            token_holder,
            8880000000u64,
        )
        .await;
    }

    async fn transfer_spl_token(
        banks_client: &mut BanksClient,
        recent_blockhash: Hash,
        owner: &Keypair,
        from: Pubkey,
        mint_account: Pubkey,
        to: Pubkey,
        amount: u64,
    ) {
        let holder = token_instruction::transfer(
            &spl_token::id(),
            &from,
            &to,
            &owner.pubkey(),
            &[&owner.pubkey()],
            amount,
        )
        .unwrap();

        let mut transaction = Transaction::new_with_payer(&[holder], Some(&owner.pubkey()));
        transaction.sign(&[&owner], recent_blockhash);
        assert_matches!(banks_client.process_transaction(transaction).await, Ok(()));
    }

    async fn create_token_holder_to(
        banks_client: &mut BanksClient,
        owner: &Keypair,
        mint_account: &Pubkey,
        recent_blockhash: Hash,
    ) -> Result<Pubkey, TransportError> {
        let holder_account = Keypair::new();
        let lamports_to_send = 1_000_000000;
        let create_account_instruction = system_instruction::create_account(
            &owner.pubkey(),
            &holder_account.pubkey(),
            lamports_to_send,
            TokenAccount::LEN as u64,
            &spl_token::id(),
        );

        let holder = token_instruction::initialize_account3(
            &spl_token::id(),
            &holder_account.pubkey(),
            &mint_account,
            &owner.pubkey(),
        )
        .unwrap();

        let mut tx = Transaction::new_with_payer(
            &[create_account_instruction, holder],
            Some(&owner.pubkey()),
        );
        tx.sign(&[&owner, &holder_account], recent_blockhash);
        assert_matches!(banks_client.process_transaction(tx).await, Ok(()));
        let account = banks_client
            .get_account(holder_account.pubkey())
            .await
            .unwrap()
            .unwrap();
        println!("to holder {:?}", account);

        Ok(holder_account.pubkey())
    }


    #[tokio::test]
    async fn test_node(){
        let (program_id, new_account, contract_pda, mut banks_client, payer, recent_blockhash) =
            initialize_contract().await;
        let rent = Pubkey::from_str("SysvarRent111111111111111111111111111111111").unwrap();
        let node_key = Pubkey::new_unique();
        let node_pda = add_node(&program_id, contract_pda, &mut banks_client, &payer, recent_blockhash, rent, &node_key).await;


        let close_node_inx= EngageInstruction::CloseNode;
        let mut buff = vec![0u8; 1];
        let instr = close_node_inx.pack(&mut buff);
        if let Err(error) = instr {
            print!("{:?}", error);
        }
        //0. admin_account 1. contract_account 2. node_account
        let accounts = vec![
            AccountMeta::new(payer.pubkey(), true),
            AccountMeta::new(contract_pda, false),
            AccountMeta::new(node_pda, false),
        ];
        let instruction = Instruction::new_with_bytes(program_id, buff.as_ref(), accounts);
        let mut transaction = Transaction::new_with_payer(&[instruction], Some(&payer.pubkey()));
        transaction.sign(&[&payer], recent_blockhash);
        assert_matches!(banks_client.process_transaction(transaction).await, Ok(()));
        let node_data = banks_client.get_account(node_pda).await.unwrap().unwrap();
        let node = Node::unpack(&node_data.data).unwrap();
        println!("{:?}", node);


        let open_node_inx= EngageInstruction::OpenNode;
        let mut buff = vec![0u8; 1];
        let instr = open_node_inx.pack(&mut buff);
        if let Err(error) = instr {
            print!("{:?}", error);
        }
        //0. admin_account 1. contract_account 2. node_account
        let accounts = vec![
            AccountMeta::new(payer.pubkey(), true),
            AccountMeta::new(contract_pda, false),
            AccountMeta::new(node_pda, false),
        ];
        let instruction = Instruction::new_with_bytes(program_id, buff.as_ref(), accounts);
        let mut transaction = Transaction::new_with_payer(&[instruction], Some(&payer.pubkey()));
        transaction.sign(&[&payer], recent_blockhash);
        assert_matches!(banks_client.process_transaction(transaction).await, Ok(()));
        let node_data = banks_client.get_account(node_pda).await.unwrap().unwrap();
        let node = Node::unpack(&node_data.data).unwrap();
        println!("{:?}", node);
    }

    async fn add_node(program_id: &Pubkey, contract_pda: Pubkey, banks_client: &mut BanksClient, payer: &Keypair, recent_blockhash: Hash, rent: Pubkey, node_key: &Pubkey) -> Pubkey {
        let add_node_instruction = EngageInstruction::AddNode {
            node_key: node_key.clone(),
        };
        let (node_pda, bump_seed) = Pubkey::find_program_address(&[b"node", node_key.as_ref()], program_id);
        let mut buff = vec![0u8; 33];
        let instr = add_node_instruction.pack(&mut buff);
        if let Err(error) = instr {
            print!("{:?}", error);
        }
        println!("node_pda {:?}, node_key {:?}", node_pda, node_key);
        //0. admin_account 1. contract_account 2. node_account 3. system_program 4. rent_account
        let accounts = vec![
            AccountMeta::new(payer.pubkey(), true),
            AccountMeta::new(contract_pda, false),
            AccountMeta::new(node_pda, false),
            AccountMeta::new(system_program::id(), false),
            AccountMeta::new(rent, false),
        ];
        let instruction = Instruction::new_with_bytes(program_id.clone(), buff.as_ref(), accounts);
        let mut transaction = Transaction::new_with_payer(&[instruction], Some(&payer.pubkey()));
        transaction.sign(&[&payer], recent_blockhash);
        assert_matches!(banks_client.process_transaction(transaction).await, Ok(()));
        let node_data = banks_client.get_account(node_pda).await.unwrap().unwrap();
        let node = Node::unpack(&node_data.data).unwrap();
        println!("{:?}", node);
        node_pda
    }

    #[tokio::test]
    async fn test_mint_to() {
        let (program_id, new_account, contract_pda, mut banks_client, payer, recent_blockhash) =
            initialize_contract().await;
        let device_key = Pubkey::new_unique();
        let (mint_account, token_account) = create_token_and_mint_to(
            &mut banks_client,
            &payer,
            1000000000000000u64,
            recent_blockhash,
        )
        .await
        .unwrap();
        let rent = Pubkey::from_str("SysvarRent111111111111111111111111111111111").unwrap();
        let publish_device_instruction = EngageInstruction::PublishDevice {
            authority: payer.pubkey(),
            total_supply: 100000,
            swap_token: mint_account,
            device_key,
            interest_rate: 100,
            meta_data: "test".to_string(),
        };
        let (pda, bump_seed) =
            Pubkey::find_program_address(&[b"weiland", payer.pubkey().as_ref()], &program_id);

        let (mint_pda, mint_bump_seed) =
            Pubkey::find_program_address(&[b"TOKEN_MINT", pda.as_ref()], &program_id);
        let mut buff = vec![0u8; 312];
        let instr = publish_device_instruction.pack(&mut buff);
        if let Err(error) = instr {
            print!("{:?}", error);
        }
        print!("pda: {:?} mint_pda :{:?}", pda, mint_pda);

        let init_mint_instr = Instruction {
            program_id,
            accounts: vec![
                AccountMeta::new(payer.pubkey(), false),
                AccountMeta::new(mint_pda, false),
                AccountMeta::new(pda, false),
                AccountMeta::new(spl_token::id(), false),
                AccountMeta::new(solana_program::system_program::id(), false),
                AccountMeta::new(rent, false),
            ],
            data: vec![0],
        };
        let accounts = vec![
            AccountMeta::new(payer.pubkey(), false),
            AccountMeta::new(contract_pda, false),
            AccountMeta::new(pda, false),
            AccountMeta::new(solana_program::system_program::id(), false),
            AccountMeta::new(rent, false),
        ];
        let instruction = Instruction::new_with_bytes(program_id, buff.as_ref(), accounts);
        let lamports_to_send = 1_000_0000;
        let ix = system_instruction::transfer(&payer.pubkey(), &pda, lamports_to_send);

        let mut transaction =
            Transaction::new_with_payer(&[instruction, ix, init_mint_instr], Some(&payer.pubkey()));
        transaction.sign(&[&payer], recent_blockhash);

        assert_matches!(banks_client.process_transaction(transaction).await, Ok(()));
        let account = banks_client.get_account(pda).await.unwrap().unwrap();
        let weilandy = WeiLandDevice::unpack_from_slice(&account.data).unwrap();
        println!("{:?}", weilandy);
        let mint_account = banks_client.get_account(mint_pda).await.unwrap().unwrap();
        let mint = Mint::unpack(&mint_account.data).unwrap();
        println!("{:?}", mint);
    }

    #[tokio::test]
    async fn test_initialize() {
        let (program_id, new_account, pda, mut banks_client, payer, recent_blockhash) =
            initialize_contract().await;
        let contract = banks_client.get_account(pda).await.unwrap().unwrap();
        let cn = Contract::unpack_from_slice(&contract.data).unwrap();
        print!("{:?}， pay pubkey {:?}", cn, payer.pubkey());
    }

    #[tokio::test]
    async fn test_add_operator() {
        //initialize contract
        let (program_id, new_account, pda, mut banks_client, payer, recent_blockhash) =
            initialize_contract().await;
        // add operator

        add_operator(
            program_id,
            &new_account,
            pda,
            &mut banks_client,
            &payer,
            recent_blockhash,
        )
        .await;
    }

    async fn add_operator(
        program_id: Pubkey,
        new_account: &Keypair,
        pda: Pubkey,
        banks_client: &mut BanksClient,
        payer: &Keypair,
        recent_blockhash: Hash,
    ) {
        let add_instruction = EngageInstruction::AddOperator {
            operator: new_account.pubkey(),
        };
        let mut buff = vec![0u8; 33];
        let instr = add_instruction.pack(&mut buff);
        if let Err(error) = instr {
            print!("{:?}", error);
        }
        let accounts = vec![
            AccountMeta::new(pda, false),
            AccountMeta::new(payer.pubkey(), true),
        ];
        let instruction = Instruction::new_with_bytes(program_id, buff.as_ref(), accounts);
        let mut transaction1 = Transaction::new_with_payer(&[instruction], Some(&payer.pubkey()));
        transaction1.sign(&[&payer], recent_blockhash);

        assert_matches!(banks_client.process_transaction(transaction1).await, Ok(()));
        let contract = banks_client.get_account(pda).await.unwrap().unwrap();
        let cn = Contract::unpack_from_slice(&contract.data).unwrap();
        print!("{:?}", cn);
    }

    #[tokio::test]
    async fn test_initialize_reward_pool() {
        let program_id = Pubkey::new_unique();
        let new_account = Keypair::new();
        let mut program_test = ProgramTest::new(
            "bpf_program_template",
            program_id,
            processor!(process_instruction),
        );
        program_test.add_account(
            new_account.pubkey(),
            Account {
                lamports: 100000,
                data: vec![0_u8; 10],
                owner: program_id.clone(),
                ..Account::default()
            },
        );
        let (mut banks_client, payer, recent_blockhash) = program_test.start().await;
        let (pda, bump_seed) = Pubkey::find_program_address(&[b"reword_pool"], &program_id);
        let (holder_pda, holder_bump_seed) =
            Pubkey::find_program_address(&[b"reword_pool", &pda.as_ref()], &program_id);

        let (mint_account, holder) = create_token_and_mint_to(
            &mut banks_client,
            &payer,
            1000000000000000u64,
            recent_blockhash,
        )
        .await
        .expect("TODO: panic message");
        initialize_reward_pool(
            &mut banks_client,
            recent_blockhash,
            &program_id,
            &payer,
            mint_account,
            holder,
            &pda,
            &holder_pda,
            1000000000000u64,
        )
        .await;
    }

    async fn initialize_reward_pool(
        banks_client: &mut BanksClient,
        recent_blockhash: Hash,
        program_id: &Pubkey,
        owner: &Keypair,
        mint_account: Pubkey,
        from_token: Pubkey,
        pda: &Pubkey,
        holder_pda: &Pubkey,
        amount: u64,
    ) {
        let rent = Pubkey::from_str("SysvarRent111111111111111111111111111111111").unwrap();

        let instru = EngageInstruction::InitializeRewardPool {
            total_supply: amount,
        };
        let mut buff = vec![0u8; 9];
        let _ = instru.pack(&mut buff).unwrap();
        //1 admin account 2 from account 3 mint account 4 reward pool account 5 to account 6 system program 7 token program 8 rent
        let accounts = vec![
            AccountMeta::new(owner.pubkey(), false),
            AccountMeta::new(from_token, false),
            AccountMeta::new(mint_account, false),
            AccountMeta::new(pda.clone(), false),
            AccountMeta::new(holder_pda.clone(), false),
            AccountMeta::new(system_program::id(), false),
            AccountMeta::new(spl_token::id(), false),
            AccountMeta::new(rent, false),
        ];
        let instruction = Instruction::new_with_bytes(*program_id, buff.as_ref(), accounts);
        let mut transaction = Transaction::new_with_payer(&[instruction], Some(&owner.pubkey()));
        transaction.sign(&[&owner], recent_blockhash);
        assert_matches!(banks_client.process_transaction(transaction).await, Ok(()));

        let reward_pool = banks_client
            .get_account(pda.clone())
            .await
            .unwrap()
            .unwrap();
        let reward_pool_obj = RewardTokenPool::unpack_from_slice(&reward_pool.data).unwrap();
        println!("{:?}", reward_pool_obj);

        let token_holder = banks_client
            .get_account(holder_pda.clone())
            .await
            .unwrap()
            .unwrap();
        let token_holder_obj = TokenAccount::unpack_from_slice(&token_holder.data).unwrap();
        println!("{:?}", token_holder_obj);
    }

    #[tokio::test]
    async fn test_remove_operator() {
        let (program_id, new_account, pda, mut banks_client, payer, recent_blockhash) =
            initialize_contract().await;

        let add_instruction = EngageInstruction::AddOperator {
            operator: new_account.pubkey(),
        };
        let mut buff = vec![0u8; 33];
        let instr = add_instruction.pack(&mut buff);
        if let Err(error) = instr {
            print!("{:?}", error);
        }
        let accounts = vec![
            AccountMeta::new(pda, false),
            AccountMeta::new(payer.pubkey(), true),
        ];
        let instruction = Instruction::new_with_bytes(program_id, buff.as_ref(), accounts);
        let mut transaction1 = Transaction::new_with_payer(&[instruction], Some(&payer.pubkey()));
        transaction1.sign(&[&payer], recent_blockhash);

        assert_matches!(banks_client.process_transaction(transaction1).await, Ok(()));
        let contract = banks_client.get_account(pda).await.unwrap().unwrap();
        let cn = Contract::unpack_from_slice(&contract.data).unwrap();
        print!("{:?}", cn);

        let remove_instruction = EngageInstruction::RemoveOperator {
            operator: new_account.pubkey(),
        };
        let mut buff = vec![0u8; 33];
        let instr = remove_instruction.pack(&mut buff);
        if let Err(error) = instr {
            println!("{:?}", error);
        }
        let accounts = vec![
            AccountMeta::new(pda, false),
            AccountMeta::new(payer.pubkey(), true),
        ];
        let instruction = Instruction::new_with_bytes(program_id, buff.as_ref(), accounts);
        let mut transaction2 = Transaction::new_with_payer(&[instruction], Some(&payer.pubkey()));
        transaction2.sign(&[&payer], recent_blockhash);

        assert_matches!(banks_client.process_transaction(transaction2).await, Ok(()));
        let contract = banks_client.get_account(pda).await.unwrap().unwrap();
        let cn = Contract::unpack_from_slice(&contract.data).unwrap();
        println!("{:?}", cn);
    }

    async fn initialize_contract() -> (Pubkey, Keypair, Pubkey, BanksClient, Keypair, Hash) {
        let program_id = Pubkey::new_unique();
        let new_account = Keypair::new();
        let (pda, bump_seed) = Pubkey::find_program_address(&[b"weiland_contract"], &program_id);
        let mut program_test = ProgramTest::new(
            "bpf_program_template",
            program_id,
            processor!(process_instruction),
        );
        program_test.add_account(
            new_account.pubkey(),
            Account {
                lamports: 100000000000,
                data: vec![0_u8; 0],
                owner: system_program::id(),
                executable: false,
                ..Account::default()
            },
        );

        let (mut banks_client, payer, recent_blockhash) = program_test.start().await;

        let instr = EngageInstruction::Initialize {
            admin: payer.pubkey(),
        };
        let mut buff = vec![0u8; 33];
        let instr = instr.pack(&mut buff);
        if let Err(error) = instr {
            print!("{:?}", error);
        }
        let rent = Pubkey::from_str("SysvarRent111111111111111111111111111111111").unwrap();
        let accounts = vec![
            AccountMeta::new(pda, false),
            AccountMeta::new(payer.pubkey(), true),
            AccountMeta::new(solana_program::system_program::id(), false),
            AccountMeta::new(rent, false),
        ];
        let instruction = Instruction::new_with_bytes(program_id, buff.as_ref(), accounts);
        print!("pda:{:?}", pda);
        let mut transaction = Transaction::new_with_payer(&[instruction], Some(&payer.pubkey()));
        transaction.sign(&[&payer], recent_blockhash);

        assert_matches!(banks_client.process_transaction(transaction).await, Ok(()));
        let contract_data = banks_client.get_account(pda).await.unwrap().unwrap();
        let contract = Contract::unpack_from_slice(&contract_data.data).unwrap();
        print!("contract: {:?}  payke {:?}", contract, payer.pubkey());
        (
            program_id,
            new_account,
            pda,
            banks_client,
            payer,
            recent_blockhash,
        )
    }

    #[tokio::test(flavor = "current_thread")]
    async fn test_duplicate_initialize() {
        let program_id = Pubkey::new_unique();
        let (pda, bump_seed) = Pubkey::find_program_address(&[b"weiland_contract"], &program_id);
        let mut program_test = ProgramTest::new(
            "bpf_program_template",
            program_id,
            processor!(process_instruction),
        );
        let withdraw_keypair = Keypair::new();
        let new_account = Account::new(
            Rent::default().minimum_balance(10000000000),
            0,
            &system_program::id(),
        );
        program_test.add_account(withdraw_keypair.pubkey(), new_account);

        let (mut banks_client, payer, recent_blockhash) = program_test.start().await;

        let instr = EngageInstruction::Initialize {
            admin: payer.pubkey(),
        };
        let mut buff = vec![0u8; 33];
        let instr = instr.pack(&mut buff);
        if let Err(error) = instr {
            print!("{:?}", error);
        }
        let rent = Pubkey::from_str("SysvarRent111111111111111111111111111111111").unwrap();
        let accounts = vec![
            AccountMeta::new(pda, false),
            AccountMeta::new(payer.pubkey(), true),
            AccountMeta::new(solana_program::system_program::id(), false),
            AccountMeta::new(rent, false),
        ];
        let instruction = Instruction::new_with_bytes(program_id, buff.as_ref(), accounts);
        print!("pda:{:?}", pda);
        let mut transaction = Transaction::new_with_payer(&[instruction], Some(&payer.pubkey()));

        transaction.sign(&[&payer], recent_blockhash);

        assert_matches!(
            banks_client.process_transaction(transaction.clone()).await,
            Ok(())
        );
        print!("process_transaction");

        let instr = EngageInstruction::Initialize {
            admin: withdraw_keypair.pubkey(),
        };
        let mut buff = vec![0u8; 33];
        let instr = instr.pack(&mut buff);
        if let Err(error) = instr {
            print!("{:?}", error);
        }
        let accounts = vec![
            AccountMeta::new(pda, false),
            AccountMeta::new(withdraw_keypair.pubkey(), true),
            AccountMeta::new(solana_program::system_program::id(), false),
            AccountMeta::new(rent, false),
        ];
        let instruction = Instruction::new_with_bytes(program_id, buff.as_ref(), accounts);
        let mut transaction1 =
            Transaction::new_with_payer(&[instruction], Some(&withdraw_keypair.pubkey()));

        transaction1.sign(&[&withdraw_keypair], recent_blockhash);

        assert_matches!(banks_client.process_transaction(transaction1).await, Err(_));
    }
}
