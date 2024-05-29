use arrayref::{array_mut_ref, mut_array_refs};
use num_traits::FromPrimitive;
use solana_program::msg;
use solana_program::program_error::ProgramError;
use solana_program::pubkey::Pubkey;

#[repr(C)]
#[derive(Clone, Debug, PartialEq)]
pub enum EngageInstruction {
    ///init project contract global execute once only
    Initialize { admin: Pubkey },
    ///project contract grade manage mainly add partner
    AddOperator { operator: Pubkey },

    ///remove partner
    RemoveOperator { operator: Pubkey },

    ///init global reward pool for initialize project
    InitializeRewardPool { total_supply: u64 },

    /// Publish a new device every device only one time
    PublishDevice {
        authority: Pubkey,
        total_supply: u64,
        swap_token: Pubkey,
        device_key: Pubkey,
        interest_rate: u64,
        meta_data: String,
    },
    /// Initialize device reward pool one time  for every device
    InitializeAccount,

    CloseNode,

    OpenNode,
    AddNode{
        node_key: Pubkey
    },
    /// buy device share
    MintTo {
        /// The amount of new tokens to mint
        amount: u64,
    },

    ///start device mint , can receive reward
    StartMint, //start mint

    ///upload reward to reward pool
    UploadReward {
        /// The amount of new tokens to mint
        amount: u64,
    },
    ///user claim reward
    ClaimReward {
        /// The amount of new tokens to mint
        amount: u64,
    },
    WithdrawReward {
        /// The amount of new tokens to mint
        amount: u64,
    },
    ///transfer share to other
    TransferShare,
}
impl EngageInstruction {
    pub fn unpack(input: &[u8]) -> Result<Self, ProgramError> {
        let (&tag, rest) = input.split_first().ok_or(ProgramError::Custom(1))?;
        Ok(match tag {
            0 => Self::InitializeAccount,
            1 => {
                let amount = Self::unpack_amount(rest)?;
                Self::MintTo { amount }
            }
            2 => {
                msg!("unpack PublishDevice {}", rest.len());
                let (authority, rest) = Self::unpack_pubkey(rest)?;
                let (total_supply, rest) = Self::unpack_u64(rest)?;
                let (swap_token, rest) = Self::unpack_pubkey(rest)?;
                let (device_key, rest) = Self::unpack_pubkey(rest)?;
                let (interest_rate, _rest) = Self::unpack_u64(rest)?;
                let (len, meta) = Self::unpack_u32(_rest)?;
                let meta_data = String::from_utf8(meta[0..len as usize].to_vec()).unwrap();
                Self::PublishDevice {
                    authority,
                    total_supply,
                    swap_token,
                    device_key,
                    interest_rate,
                    meta_data,
                }
            }
            3 => {
                let admin = Pubkey::new_from_array(rest.try_into().unwrap());
                Self::Initialize { admin }
            }
            4 => {
                let operator = Pubkey::new_from_array(rest.try_into().unwrap());
                Self::AddOperator { operator }
            }
            5 => {
                let operator = Pubkey::new_from_array(rest.try_into().unwrap());
                Self::RemoveOperator { operator }
            }
            6 => {
                let total_supply = Self::unpack_amount(rest)?;
                Self::InitializeRewardPool { total_supply }
            }
            7 => Self::StartMint,
            8 => {
                let amount = Self::unpack_amount(rest)?;
                Self::UploadReward { amount }
            }
            9 => {
                let amount = Self::unpack_amount(rest)?;
                Self::ClaimReward { amount }
            }
            10 => Self::TransferShare,
            11 => {
                let amount = Self::unpack_amount(rest)?;
                Self::WithdrawReward { amount }
            }
            12=>Self::CloseNode,
            13=>{
                Self::OpenNode
            }
            14 =>{
                let (node_key,_) = Self::unpack_pubkey(rest).unwrap();
                Self::AddNode { node_key }
            }
            _ => return Err(ProgramError::Custom(2)),
        })
    }
    pub fn pack(&self, dst: &mut [u8]) -> Result<(), ProgramError> {
        match self {
            EngageInstruction::InitializeAccount => {
                dst[0] = 0;
            }
            EngageInstruction::MintTo { amount } => {
                dst[0] = 1;
                let output = array_mut_ref![dst, 1, 8];
                output.copy_from_slice(&amount.to_le_bytes());
            }
            EngageInstruction::PublishDevice {
                authority,
                total_supply,
                swap_token,
                device_key,
                interest_rate,
                meta_data,
            } => {
                dst[0] = 2;
                let output = array_mut_ref![dst, 1, 116];
                let (
                    authority_dst,
                    total_supply_dst,
                    swap_token_dst,
                    device_key_dst,
                    interest_rate_dst,
                    meta_data_dst,
                ) = mut_array_refs![output, 32, 8, 32, 32, 8, 4];
                authority_dst.copy_from_slice(authority.as_ref());
                total_supply_dst.copy_from_slice(&total_supply.to_le_bytes());
                swap_token_dst.copy_from_slice(swap_token.as_ref());
                device_key_dst.copy_from_slice(device_key.as_ref());
                interest_rate_dst.copy_from_slice(&interest_rate.to_le_bytes());
                meta_data_dst.copy_from_slice(
                    &u32::from_usize(meta_data.len())
                        .and_then(|ref data| Some(data.to_le_bytes()))
                        .unwrap()[..],
                );
                dst[117..].copy_from_slice(meta_data.as_bytes());

                // let clen=  meta_data.as_bytes().len();
                // meta_data_dst[0..clen].copy_from_slice(meta_data.as_bytes());
                // meta_data_dst[clen..].copy_from_slice(&vec![0u8; 199-clen]);
            }
            EngageInstruction::Initialize { admin } => {
                dst[0] = 3;
                let output = array_mut_ref![dst, 1, 32];
                output.copy_from_slice(admin.as_ref());
            }
            EngageInstruction::AddOperator { operator } => {
                dst[0] = 4;
                let output = array_mut_ref![dst, 1, 32];
                output.copy_from_slice(operator.as_ref());
            }
            EngageInstruction::RemoveOperator { operator } => {
                dst[0] = 5;
                let output = array_mut_ref![dst, 1, 32];
                output.copy_from_slice(operator.as_ref());
            }
            EngageInstruction::InitializeRewardPool { total_supply } => {
                dst[0] = 6;
                let output = array_mut_ref![dst, 1, 8];
                output.copy_from_slice(&total_supply.to_le_bytes());
            }
            EngageInstruction::StartMint => {
                dst[0] = 7;
            }
            EngageInstruction::UploadReward { amount } => {
                dst[0] = 8;
                let output = array_mut_ref![dst, 1, 8];
                output.copy_from_slice(&amount.to_le_bytes());
            }
            EngageInstruction::ClaimReward { amount } => {
                dst[0] = 9;
                let output = array_mut_ref![dst, 1, 8];
                output.copy_from_slice(&amount.to_le_bytes());
            }
            EngageInstruction::WithdrawReward { amount } => {
                dst[0] = 11;
                let output = array_mut_ref![dst, 1, 8];
                output.copy_from_slice(&amount.to_le_bytes());
            }
            EngageInstruction::TransferShare => {
                dst[0] = 10;
            }
            EngageInstruction::CloseNode => {
                dst[0] = 12;
            }
            EngageInstruction::OpenNode => {
                dst[0] = 13;
            }
            EngageInstruction::AddNode { node_key } => {
                dst[0] = 14;
                let output = array_mut_ref![dst, 1, 32];
                output.copy_from_slice(node_key.as_ref());
            }
        }
        Ok(())
    }
    fn unpack_pubkey(input: &[u8]) -> Result<(Pubkey, &[u8]), ProgramError> {
        let pubkey = Pubkey::new(
            input
                .get(..32)
                .ok_or(ProgramError::InvalidInstructionData)?,
        );
        Ok((pubkey, &input[32..]))
    }
    fn unpack_u64(input: &[u8]) -> Result<(u64, &[u8]), ProgramError> {
        let amount = input
            .get(..8)
            .and_then(|slice| slice.try_into().ok())
            .map(u64::from_le_bytes)
            .ok_or(ProgramError::InvalidInstructionData)?;
        Ok((amount, &input[8..]))
    }
    fn unpack_u32(input: &[u8]) -> Result<(u32, &[u8]), ProgramError> {
        let amount = input
            .get(..4)
            .and_then(|slice| slice.try_into().ok())
            .map(u32::from_le_bytes)
            .ok_or(ProgramError::InvalidInstructionData)?;
        Ok((amount, &input[4..]))
    }
    fn unpack_amount(input: &[u8]) -> Result<u64, ProgramError> {
        //解析u64 amount和 pubkey to
        let amount = input
            .get(..8)
            .and_then(|slice| slice.try_into().ok())
            .map(u64::from_le_bytes)
            .ok_or(ProgramError::InvalidInstructionData)?;
        Ok(amount)
    }
}
