import React, { useEffect, useState } from 'react';
import { calculateRealTimeAccrual } from '../lib/vesting-math';

interface Props {
  total: number;
  start: number;
  end: number;
}

export const VestingVisualizer: React.FC<Props> = ({ total, start, end }) => {
  const [current, setCurrent] = useState(0);

  useEffect(() => {
    const timer = setInterval(() => {
      const now = Math.floor(Date.now() / 1000);
      setCurrent(calculateRealTimeAccrual(total, start, end, now));
    }, 100);
    return () => clearInterval(timer);
  }, [total, start, end]);

  const progress = (current / total) * 100;

  return (
    <div className="p-6 bg-slate-900 rounded-xl border border-slate-800">
      <div className="flex justify-between mb-2">
        <span className="text-slate-400 text-sm">Real-time Accrual</span>
        <span className="text-tide font-mono font-bold">{current.toFixed(6)} XLM</span>
      </div>
      <div className="w-full bg-slate-800 h-4 rounded-full overflow-hidden">
        <div 
          className="h-full bg-gradient-to-r from-tide to-split transition-all duration-100" 
          style={{ width: `${progress}%` }}
        />
      </div>
    </div>
  );
};
