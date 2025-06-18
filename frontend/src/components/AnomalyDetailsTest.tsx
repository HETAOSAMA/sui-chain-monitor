'use client';

interface Transaction {
  digest: string;
  sender: string;
  gas_budget: string;
  // 添加其他交易字段
}

interface Anomaly {
  anomaly_type: string;
  count: number;
  transactions?: Transaction[] | null;
  addresses?: { address: string; count: number }[] | null;
}

interface AnomalyDetailsProps {
  anomalies: Anomaly[];
}

export default function AnomalyDetailsTest({ anomalies }: AnomalyDetailsProps) {
  return (
    <div className="bg-white rounded-lg shadow-sm border border-gray-200 p-6">
      <h3 className="text-lg font-semibold text-gray-900 mb-4">异常交易详情 (测试版)</h3>
      <div className="text-sm text-gray-600">
        异常数量: {anomalies.length}
      </div>
    </div>
  );
}
