/**
 * Mirror of the On-Chain Vesting Logic
 * Used for real-time UI updates without hitting the RPC every second.
 */
export const calculateAccrual = (
  totalAmount: bigint,
  startTime: number,
  endTime: number,
  now: number
): bigint => {
  if (now <= startTime) return BigInt(0);
  if (now >= endTime) return totalAmount;
  
  const duration = BigInt(endTime - startTime);
  const elapsed = BigInt(now - startTime);
  
  return (totalAmount * elapsed) / duration;
};
