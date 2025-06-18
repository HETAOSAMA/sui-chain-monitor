'use client';

import { useEffect, useRef } from 'react';

interface ChartInstance {
  destroy: () => void;
  update: () => void;
}

interface GasAnalysisChartProps {
  avgGasPrice: number;
  avgGasUsed: number;
  totalGasFees: number;
  highGasTransactions: number;
}

export default function GasAnalysisChart({ 
  avgGasPrice, 
  avgGasUsed, 
  totalGasFees, 
  highGasTransactions 
}: GasAnalysisChartProps) {
  const chartRef = useRef<HTMLCanvasElement>(null);
  const chartInstance = useRef<ChartInstance | null>(null);

  const formatNumber = (num: number) => {
    if (num >= 1e9) return `${(num / 1e9).toFixed(2)}B`;
    if (num >= 1e6) return `${(num / 1e6).toFixed(2)}M`;
    if (num >= 1e3) return `${(num / 1e3).toFixed(2)}K`;
    return num.toLocaleString();
  };

  useEffect(() => {
    const initChart = async () => {
      if (!chartRef.current) return;

      try {
        // 动态导入Chart.js
        const { Chart, registerables } = await import('chart.js');
        Chart.register(...registerables);

        if (chartInstance.current) {
          chartInstance.current.destroy();
        }

        const ctx = chartRef.current.getContext('2d');
        if (!ctx) return;

        const data = [
          { label: '平均Gas价格', value: avgGasPrice, color: '#3b82f6' },
          { label: '平均Gas使用量', value: avgGasUsed / 1000, color: '#10b981' },
          { label: '高Gas交易数', value: highGasTransactions, color: '#f59e0b' },
        ];

        const config = {
          type: 'doughnut' as const,
          data: {
            labels: data.map(item => item.label),
            datasets: [{
              data: data.map(item => item.value),
              backgroundColor: data.map(item => item.color),
              borderWidth: 2,
              borderColor: '#ffffff',
            }]
          },
          options: {
            responsive: true,
            maintainAspectRatio: false,
            plugins: {
              legend: {
                position: 'bottom' as const,
                labels: {
                  padding: 20,
                  usePointStyle: true,
                }
              },
              tooltip: {
                callbacks: {
                  label: function(context: { label?: string; parsed: number }) {
                    const label = context.label || '';
                    const value = context.parsed;
                    if (label.includes('Gas使用量')) {
                      return `${label}: ${formatNumber(value * 1000)}`;
                    }
                    return `${label}: ${formatNumber(value)}`;
                  }
                }
              }
            },
            cutout: '60%',
          }
        };

        chartInstance.current = new Chart(ctx, config);
      } catch (error) {
        console.error('Failed to load Chart.js:', error);
      }
    };

    initChart();

    return () => {
      if (chartInstance.current) {
        chartInstance.current.destroy();
      }
    };
  }, [avgGasPrice, avgGasUsed, totalGasFees, highGasTransactions]);

  return (
    <div className="bg-white rounded-lg shadow-sm border border-gray-200 p-6">
      <div className="flex items-center justify-between mb-4">
        <h3 className="text-lg font-semibold text-gray-900">Gas 分析</h3>
        <div className="text-sm text-gray-500">
          总费用: {formatNumber(totalGasFees)}
        </div>
      </div>
      
      <div className="relative h-64">
        <canvas ref={chartRef}></canvas>
      </div>
      
      <div className="mt-4 grid grid-cols-2 gap-4 text-sm">
        <div className="bg-gray-50 rounded-lg p-3">
          <div className="text-gray-600">平均Gas价格</div>
          <div className="text-lg font-semibold text-blue-600">{formatNumber(avgGasPrice)}</div>
        </div>
        <div className="bg-gray-50 rounded-lg p-3">
          <div className="text-gray-600">平均Gas使用量</div>
          <div className="text-lg font-semibold text-green-600">{formatNumber(avgGasUsed)}</div>
        </div>
      </div>
    </div>
  );
}
