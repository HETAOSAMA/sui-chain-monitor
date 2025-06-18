'use client';

import { useEffect, useRef } from 'react';

interface ChartInstance {
  destroy: () => void;
  update: () => void;
}

interface TransactionTypesChartProps {
  data: Record<string, number>;
}

export default function TransactionTypesChart({ data }: TransactionTypesChartProps) {
  const chartRef = useRef<HTMLCanvasElement>(null);
  const chartInstance = useRef<ChartInstance | null>(null);

  useEffect(() => {
    const initChart = async () => {
      if (!chartRef.current) return;

      try {
        // 动态导入Chart.js
        const { Chart, registerables } = await import('chart.js');
        Chart.register(...registerables);

        // 销毁之前的图表实例
        if (chartInstance.current) {
          chartInstance.current.destroy();
        }

        const ctx = chartRef.current.getContext('2d');
        if (!ctx) return;

        const labels = Object.keys(data);
        const values = Object.values(data);

        const config = {
          type: 'bar' as const,
          data: {
            labels: labels.map(label => 
              label.replace(/_/g, ' ')
                   .replace(/\b\w/g, l => l.toUpperCase())
            ),
            datasets: [{
              label: '交易数量',
              data: values,
              backgroundColor: [
                '#3b82f6',
                '#10b981',
                '#f59e0b',
                '#ef4444',
                '#8b5cf6',
                '#06b6d4',
                '#84cc16'
              ],
              borderColor: [
                '#2563eb',
                '#059669',
                '#d97706',
                '#dc2626',
                '#7c3aed',
                '#0891b2',
                '#65a30d'
              ],
              borderWidth: 1,
            }]
          },
          options: {
            responsive: true,
            maintainAspectRatio: false,
            plugins: {
              legend: {
                display: false
              },
              tooltip: {
                callbacks: {
                  label: function(context: { parsed: { y: number } }) {
                    return `交易数量: ${context.parsed.y}`;
                  }
                }
              }
            },
            scales: {
              y: {
                beginAtZero: true,
                ticks: {
                  stepSize: 1
                }
              },
              x: {
                ticks: {
                  maxRotation: 45,
                  minRotation: 0
                }
              }
            }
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
  }, [data]);

  const totalTransactions = Object.values(data).reduce((sum, count) => sum + count, 0);

  return (
    <div className="bg-white rounded-lg shadow-sm border border-gray-200 p-6">
      <div className="flex items-center justify-between mb-4">
        <h3 className="text-lg font-semibold text-gray-900">交易类型分布</h3>
        <div className="text-sm text-gray-500">
          总计: {totalTransactions} 笔
        </div>
      </div>
      
      <div className="relative h-64">
        <canvas ref={chartRef}></canvas>
      </div>
      
      <div className="mt-4">
        <div className="grid grid-cols-2 gap-2 text-sm">
          {Object.entries(data).map(([type, count]) => (
            <div key={type} className="flex items-center justify-between p-2 bg-gray-50 rounded">
              <span className="text-gray-600 capitalize">
                {type.replace(/_/g, ' ')}
              </span>
              <span className="font-semibold text-gray-900">{count}</span>
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}
