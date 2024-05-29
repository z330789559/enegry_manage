use arrayref::{array_mut_ref, array_ref, array_refs, mut_array_refs};
use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::program_error::ProgramError;
use solana_program::program_pack::{IsInitialized, Pack, Sealed};
use solana_program::pubkey::Pubkey;

#[repr(C)]
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Contract {
    pub is_initialized: bool,
    pub admin: Pubkey,
    pub operators: Vec<Pubkey>,
}

impl IsInitialized for Contract {
    fn is_initialized(&self) -> bool {
        self.is_initialized
    }
}

// 将数据打包到字节数组
impl Sealed for Contract {}

impl Pack for Contract {
    const LEN: usize = 1 + 32 + 4 + 32 * 10; // Admin pubkey + num of operators (u32) + up to 10 operators pubkey
    fn pack_into_slice(&self, dst: &mut [u8]) {
        let (is_initialized_dst, rest) = dst.split_at_mut(1);
        is_initialized_dst[0] = self.is_initialized as u8;
        let (admin_dst, rest) = rest.split_at_mut(32);
        admin_dst.copy_from_slice(self.admin.as_ref());

        let (num_operators_dst, mut operators_dst) = rest.split_at_mut(4);
        let num_operators = self.operators.len() as u32;
        num_operators_dst.copy_from_slice(&num_operators.to_le_bytes());

        for (_, operator) in self.operators.iter().enumerate() {
            let (operator_dst, rest) = operators_dst.split_at_mut(32);
            operator_dst.copy_from_slice(operator.as_ref());
            operators_dst = rest;
        }
    }

    fn unpack_from_slice(src: &[u8]) -> Result<Self, ProgramError> {
        if src.len() < 33 {
            return Err(ProgramError::InvalidAccountData);
        }
        let (is_initialized_src, src) = src.split_at(1);
        let is_initialized = is_initialized_src[0] == 1;
        let (admin_src, rest) = src.split_at(32);
        let admin = Pubkey::new_from_array(admin_src.try_into().unwrap());

        let (num_operators_src, mut operators_src) = rest.split_at(4);
        let num_operators = u32::from_le_bytes(num_operators_src.try_into().unwrap()) as usize;

        let mut operators = Vec::with_capacity(num_operators);
        for _ in 0..num_operators {
            let (operator_src, rest) = operators_src.split_at(32);
            let operator = Pubkey::new_from_array(operator_src.try_into().unwrap());
            operators.push(operator);
            operators_src = rest;
        }

        Ok(Self {
            is_initialized,
            admin,
            operators,
        })
    }
}




#[repr(C)]
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Node {
    pub is_initialized: bool,
    pub status:bool,
    pub admin: Pubkey,
    pub operator: Pubkey,
}


impl IsInitialized for Node {
    fn is_initialized(&self) -> bool {
        self.is_initialized
    }
}


impl Sealed for Node {}

impl Pack for Node {
    const LEN: usize = 1 + 1 + 32 + 32 ; // Admin pubkey + num of operators (u32) + up to 10 operators pubkey
    fn pack_into_slice(&self, dst: &mut [u8]) {
        let (is_initialized_dst, rest) = dst.split_at_mut(1);
        is_initialized_dst[0] = self.is_initialized as u8;
        let (status, rest) = rest.split_at_mut(1);
        status[0] = self.status as u8;
        let (admin_dst, rest) = rest.split_at_mut(32);
        admin_dst.copy_from_slice(self.admin.as_ref());

        let (operator_dst, rest) = rest.split_at_mut(32);
        operator_dst.copy_from_slice(self.operator.as_ref());

    }

    fn unpack_from_slice(src: &[u8]) -> Result<Self, ProgramError> {
        if src.len() < 64 {
            return Err(ProgramError::InvalidAccountData);
        }
        let (is_initialized_src, src) = src.split_at(1);
        let is_initialized = is_initialized_src[0] == 1;
        let (status_src, src) = src.split_at(1);
        let status = status_src[0] == 1;
        let (admin_src, rest) = src.split_at(32);
        let admin = Pubkey::new_from_array(admin_src.try_into().unwrap());

        let (operator_src, rest) = rest.split_at(32);
        let operator = Pubkey::new_from_array(operator_src.try_into().unwrap());

        Ok(Self {
            is_initialized,
            status,
            admin,
            operator,
        })
    }
}



#[repr(C)]
#[derive(BorshSerialize, BorshDeserialize, Debug, Clone)]
pub struct WeiLandDevice {
    pub is_initialized: bool,
    pub is_start: bool,
    pub bump: u8,            //设备的seed
    pub authority: Pubkey,   //设备拥有者
    pub total_supply: u64,   //总供应量
    pub current_supply: u64, //当前供应量
    pub swap_token: Pubkey,  // 购买token的mint 地址
    pub pool_token: Pubkey,  //购买token 池子token holder地址
    pub device_key: Pubkey,  //设备的公钥
    pub interest_rate: u64,  //汇率
    pub total_reward: u64,
    pub meta_data: String, //设备元数据; 200 chars max
}

#[repr(C)]
#[derive(BorshSerialize, BorshDeserialize, Debug, Clone)]
pub struct RewardTokenPool {
    pub is_initialized: bool,
    pub mint_address: Pubkey,   //奖励token mint地址
    pub holder_address: Pubkey, //奖励token holder地址
    pub total_reward: u64,      //总奖励
    pub remain_reward: u64,     //剩余奖励
}
impl Sealed for RewardTokenPool {}
impl RewardTokenPool {
    const LEN: usize = 1 + 32 + 32 + 8 + 8;
}

impl Pack for RewardTokenPool {
    const LEN: usize = RewardTokenPool::LEN;
    fn pack_into_slice(&self, output: &mut [u8]) {
        let output = array_mut_ref![output, 0, RewardTokenPool::LEN];
        let (
            is_initialized_dst,
            mint_address_dst,
            holder_address_dst,
            total_reward_dst,
            remain_reward_dst,
        ) = mut_array_refs![output, 1, 32, 32, 8, 8];
        let RewardTokenPool {
            is_initialized,
            mint_address,
            holder_address,
            total_reward,
            remain_reward,
        } = self;
        is_initialized_dst[0] = *is_initialized as u8;
        mint_address_dst.copy_from_slice(mint_address.as_ref());
        holder_address_dst.copy_from_slice(holder_address.as_ref());
        total_reward_dst.copy_from_slice(&total_reward.to_le_bytes());
        remain_reward_dst.copy_from_slice(&remain_reward.to_le_bytes());
    }
    fn unpack_from_slice(src: &[u8]) -> Result<Self, ProgramError> {
        if src.len() != RewardTokenPool::LEN {
            return Err(ProgramError::InvalidAccountData);
        }
        let src = array_ref![src, 0, RewardTokenPool::LEN];
        let (is_initialized, mint_address, holder_address, total_reward, remain_reward) =
            array_refs![src, 1, 32, 32, 8, 8];
        Ok(RewardTokenPool {
            is_initialized: is_initialized[0] == 1,
            mint_address: Pubkey::new_from_array(*mint_address),
            holder_address: Pubkey::new_from_array(*holder_address),
            total_reward: u64::from_le_bytes(*total_reward),
            remain_reward: u64::from_le_bytes(*remain_reward),
        })
    }
}

impl WeiLandDevice {
    const LEN: usize = 1 + 1 + 32 + 1 + 8 + 8 + 32 + 32 + 32 + 8 + 8 + 4 + 200;
}

impl Sealed for WeiLandDevice {}

impl Pack for WeiLandDevice {
    const LEN: usize = WeiLandDevice::LEN;
    fn pack_into_slice(&self, output: &mut [u8]) {
        let output = array_mut_ref![output, 0, WeiLandDevice::LEN];
        let (
            is_initialized_dst,
            is_start_dist,
            authority_dst,
            bump_dst,
            total_supply_dst,
            current_supply_dst,
            swap_token_dst,
            pool_token_dst,
            device_key_dst,
            interest_rate_dst,
            total_reward_dst,
            meta_len_dst,
            meta_data_dst,
        ) = mut_array_refs![output, 1, 1, 32, 1, 8, 8, 32, 32, 32, 8, 8, 4, 200];
        let WeiLandDevice {
            is_initialized,
            is_start,
            authority,
            bump,
            total_supply,
            current_supply,
            swap_token,
            pool_token,
            device_key,
            interest_rate,
            meta_data,
            total_reward,
        } = self;
        let meta_len = meta_data.len() as u32;
        is_initialized_dst[0] = *is_initialized as u8;
        is_start_dist[0] = *is_start as u8;
        authority_dst.copy_from_slice(authority.as_ref());
        bump_dst[0] = *bump;
        total_supply_dst.copy_from_slice(&total_supply.to_le_bytes());
        current_supply_dst.copy_from_slice(&current_supply.to_le_bytes());
        swap_token_dst.copy_from_slice(swap_token.as_ref());
        pool_token_dst.copy_from_slice(pool_token.as_ref());
        device_key_dst.copy_from_slice(device_key.as_ref());
        interest_rate_dst.copy_from_slice(&interest_rate.to_le_bytes());
        total_reward_dst.copy_from_slice(&total_reward.to_le_bytes());
        meta_len_dst.copy_from_slice(&meta_len.to_le_bytes());
        meta_data_dst[..meta_data.len()].copy_from_slice(meta_data.as_bytes());
    }
    fn unpack_from_slice(src: &[u8]) -> Result<Self, ProgramError> {
        if src.len() != WeiLandDevice::LEN {
            return Err(ProgramError::InvalidAccountData);
        }
        let src = array_ref![src, 0, WeiLandDevice::LEN];
        let (
            is_initialized,
            is_start,
            authority,
            bump,
            total_supply,
            current_supply,
            swap_token,
            pool_token,
            device_key,
            interest_rate,
            total_reward,
            meta_len,
            meta_data,
        ) = array_refs![src, 1, 1, 32, 1, 8, 8, 32, 32, 32, 8, 8, 4, 200];
        let len = u32::from_le_bytes(*meta_len) as usize;
        let meta = &meta_data[0..len];
        Ok(WeiLandDevice {
            is_initialized: is_initialized[0] == 1,
            is_start: is_start[0] == 1,
            authority: Pubkey::new_from_array(*authority),
            bump: bump[0],
            total_supply: u64::from_le_bytes(*total_supply),
            current_supply: u64::from_le_bytes(*current_supply),
            swap_token: Pubkey::new_from_array(*swap_token),
            pool_token: Pubkey::new_from_array(*pool_token),
            device_key: Pubkey::new_from_array(*device_key),
            interest_rate: u64::from_le_bytes(*interest_rate),
            total_reward: u64::from_le_bytes(*total_reward),
            meta_data: String::from_utf8(meta.to_vec()).unwrap(),
        })
    }
}

impl IsInitialized for WeiLandDevice {
    fn is_initialized(&self) -> bool {
        self.is_initialized
    }
}

#[repr(C)]
#[derive(BorshSerialize, BorshDeserialize, Debug, Clone)]
pub struct Share {
    pub is_initialized: bool,
    pub authority: Pubkey, //属于哪个地址必须地址签名
    pub amount: u64,
    pub device: Pubkey,    //属于哪个设备
    pub reward: u64,       //已经领取的奖励
    pub total_reward: u64, //领取时候奖励快照
}

impl Sealed for Share {}

impl Share {
    const LEN: usize = 1 + 32 + 8 + 32 + 8 + 8;
}

impl Pack for Share {
    const LEN: usize = Share::LEN;
    fn pack_into_slice(&self, output: &mut [u8]) {
        let output = array_mut_ref![output, 0, Share::LEN];
        let (
            is_initialized_dst,
            authority_dst,
            amount_dst,
            device_dst,
            reward_dst,
            total_reward_dst,
        ) = mut_array_refs![output, 1, 32, 8, 32, 8, 8];
        let Share {
            is_initialized,
            authority,
            amount,
            device,
            reward,
            total_reward,
        } = self;
        is_initialized_dst[0] = *is_initialized as u8;
        authority_dst.copy_from_slice(authority.as_ref());
        amount_dst.copy_from_slice(&amount.to_le_bytes());
        device_dst.copy_from_slice(device.as_ref());
        reward_dst.copy_from_slice(&reward.to_le_bytes());
        total_reward_dst.copy_from_slice(&total_reward.to_le_bytes());
    }
    fn unpack_from_slice(src: &[u8]) -> Result<Self, ProgramError> {
        if src.len() != Share::LEN {
            return Err(ProgramError::InvalidAccountData);
        }
        let src = array_ref![src, 0, Share::LEN];
        let (is_initialized, authority, amount, device, reward, total_reward) =
            array_refs![src, 1, 32, 8, 32, 8, 8];
        Ok(Share {
            is_initialized: is_initialized[0] == 1,
            authority: Pubkey::new_from_array(*authority),
            amount: u64::from_le_bytes(*amount),
            device: Pubkey::new_from_array(*device),
            reward: u64::from_le_bytes(*reward),
            total_reward: u64::from_le_bytes(*total_reward),
        })
    }
}

impl IsInitialized for Share {
    fn is_initialized(&self) -> bool {
        self.is_initialized
    }
}
