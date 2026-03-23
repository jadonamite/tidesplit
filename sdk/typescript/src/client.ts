import { Contract, Address, networks } from '@stellar/stellar-sdk';

export class TideSplitClient {
  constructor(public contractId: string, public network: string) {}

  async getClaimableAmount(userAddress: string): Promise<bigint> {
    // Logic to call the Soroban RPC for 'get_accrued'
    return BigInt(0); 
  }
}
