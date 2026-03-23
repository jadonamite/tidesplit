export function calculateRealTimeAccrual(
  total: number,
  start: number,
  end: number,
  now: number
): number {
  if (now <= start) return 0;
  if (now >= end) return total;
  const elapsed = now - start;
  const duration = end - start;
  return (total * elapsed) / duration;
}
