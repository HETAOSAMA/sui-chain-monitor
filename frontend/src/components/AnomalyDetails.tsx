'use client';

import { useState } from 'react';

interface Transaction {
  digest: string;
  sender: string;
  gas_cost?: number | null;
  gas_price?: number | null;
  object_changes_count?: number | null;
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

export default function AnomalyDetails({ anomalies }: AnomalyDetailsProps) {
  const [activeTab, setActiveTab] = useState(0);

  // 调试信息
  console.log('AnomalyDetails received anomalies:', anomalies);
  if (anomalies.length > 0) {
    console.log('First anomaly:', anomalies[0]);
    console.log('First anomaly type:', anomalies[0].anomaly_type);
    console.log('First anomaly transactions:', anomalies[0].transactions);
  }

  const formatAddress = (address: string) => {
    if (address.length <= 10) return address;
    return `${address.slice(0, 8)}...${address.slice(-6)}`;
  };

  const formatNumber = (num: number) => {
    if (num >= 1e9) return `${(num / 1e9).toFixed(2)}B`;
    if (num >= 1e6) return `${(num / 1e6).toFixed(2)}M`;
    if (num >= 1e3) return `${(num / 1e3).toFixed(2)}K`;
    return num.toLocaleString();
  };

  const copyToClipboard = async (text: string) => {
    try {
      await navigator.clipboard.writeText(text);
    } catch (err) {
      console.error('Failed to copy text:', err);
    }
  };

  const getTabTitle = (anomaly: Anomaly) => {
    switch (anomaly.anomaly_type) {
      case 'high_gas_cost':
        return '🔥 高Gas费';
      case 'frequent_transactions':
        return '🔄 频繁交易';
      case 'high_object_changes':
        return '🔗 复杂交易';
      default:
        return anomaly.anomaly_type;
    }
  };

  return (
    <div className="bg-white rounded-lg shadow-sm border border-gray-200">
      {/* 调试信息 */}
      {process.env.NODE_ENV === 'development' && (
        <div className="p-2 bg-yellow-50 border-b text-xs text-gray-600">
          <div>Anomalies count: {anomalies.length}</div>
          {anomalies.length > 0 && (
            <div>Active tab type: {anomalies[activeTab]?.anomaly_type}</div>
          )}
        </div>
      )}
      
      {anomalies.length === 0 ? (
        <div className="p-6 text-center text-gray-500">
          <p>暂无异常数据</p>
        </div>
      ) : (
        <div>
          {/* 标签导航 */}
          <div className="border-b border-gray-200">
            <nav className="flex space-x-8 px-6">
              {anomalies.map((anomaly, index) => (
                <button
                  key={index}
                  onClick={() => setActiveTab(index)}
                  className={`py-4 px-1 border-b-2 font-medium text-sm transition-colors ${
                    activeTab === index
                      ? 'border-blue-500 text-blue-600'
                      : 'border-transparent text-gray-500 hover:text-gray-700 hover:border-gray-300'
                  }`}
                >
                  {getTabTitle(anomaly)} ({anomaly.count})
                </button>
              ))}
            </nav>
          </div>

          {/* 内容区域 */}
          <div className="p-6">
            {anomalies[activeTab] && (
              <div>
                <div className="flex items-center justify-between mb-4">
                  <h3 className="text-lg font-semibold text-gray-900">
                    {getTabTitle(anomalies[activeTab])} 详情
                  </h3>
                  <span className="text-sm text-gray-500">
                    {anomalies[activeTab].transactions?.length || anomalies[activeTab].addresses?.length || 0} 项
                  </span>
                </div>

                {/* 如果有交易数据 */}
                {anomalies[activeTab].transactions && anomalies[activeTab].transactions && anomalies[activeTab].transactions.length > 0 && (
                  <div className="max-h-96 overflow-y-auto custom-scrollbar border border-gray-200 rounded-lg">
                    <table className="min-w-full divide-y divide-gray-200">
                      <thead className="bg-gray-50 sticky top-0">
                        <tr>
                          <th className="px-4 py-3 text-left text-xs font-medium text-gray-500 uppercase tracking-wider">
                            交易摘要
                          </th>
                          <th className="px-4 py-3 text-left text-xs font-medium text-gray-500 uppercase tracking-wider">
                            发送者
                          </th>
                          {anomalies[activeTab].anomaly_type === 'high_gas_cost' && (
                            <>
                              <th className="px-4 py-3 text-left text-xs font-medium text-gray-500 uppercase tracking-wider">
                                Gas费用
                              </th>
                              <th className="px-4 py-3 text-left text-xs font-medium text-gray-500 uppercase tracking-wider">
                                Gas价格
                              </th>
                            </>
                          )}
                          {anomalies[activeTab].anomaly_type === 'high_object_changes' && (
                            <th className="px-4 py-3 text-left text-xs font-medium text-gray-500 uppercase tracking-wider">
                              对象变化数
                            </th>
                          )}
                        </tr>
                      </thead>
                      <tbody className="bg-white divide-y divide-gray-200">
                        {anomalies[activeTab].transactions && anomalies[activeTab].transactions.map((tx, index) => (
                          <tr key={tx.digest} className="hover:bg-gray-50">
                            <td className="px-4 py-3 text-sm font-mono text-gray-900">
                              <div className="flex items-center justify-between group">
                                <div className="max-w-32 truncate" title={tx.digest}>
                                  {formatAddress(tx.digest)}
                                </div>
                                <button
                                  onClick={() => copyToClipboard(tx.digest)}
                                  className="opacity-0 group-hover:opacity-100 p-1 text-gray-400 hover:text-gray-600 hover:bg-gray-200 rounded transition-all ml-2"
                                  title="复制交易摘要"
                                >
                                  <svg className="w-3 h-3" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M8 16H6a2 2 0 01-2-2V6a2 2 0 012-2h8a2 2 0 012 2v2m-6 12h8a2 2 0 002-2v-8a2 2 0 00-2-2h-8a2 2 0 00-2 2v8a2 2 0 002 2z" />
                                  </svg>
                                </button>
                              </div>
                            </td>
                            <td className="px-4 py-3 text-sm font-mono text-gray-900">
                              <div className="flex items-center justify-between group">
                                <div className="max-w-32 truncate" title={tx.sender}>
                                  {formatAddress(tx.sender)}
                                </div>
                                <button
                                  onClick={() => copyToClipboard(tx.sender)}
                                  className="opacity-0 group-hover:opacity-100 p-1 text-gray-400 hover:text-gray-600 hover:bg-gray-200 rounded transition-all ml-2"
                                  title="复制发送者地址"
                                >
                                  <svg className="w-3 h-3" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M8 16H6a2 2 0 01-2-2V6a2 2 0 012-2h8a2 2 0 012 2v2m-6 12h8a2 2 0 002-2v-8a2 2 0 00-2-2h-8a2 2 0 00-2 2v8a2 2 0 002 2z" />
                                  </svg>
                                </button>
                              </div>
                            </td>
                            {anomalies[activeTab].anomaly_type === 'high_gas_cost' && (
                              <>
                                <td className="px-4 py-3 whitespace-nowrap text-sm text-gray-900">
                                  {tx.gas_cost ? formatNumber(tx.gas_cost) : 'N/A'}
                                </td>
                                <td className="px-4 py-3 whitespace-nowrap text-sm text-gray-900">
                                  {tx.gas_price || 'N/A'}
                                </td>
                              </>
                            )}
                            {anomalies[activeTab].anomaly_type === 'high_object_changes' && (
                              <td className="px-4 py-3 whitespace-nowrap text-sm text-gray-900">
                                {tx.object_changes_count || 'N/A'}
                              </td>
                            )}
                          </tr>
                        ))}
                      </tbody>
                    </table>
                  </div>
                )}

                {/* 如果有地址数据 */}
                {anomalies[activeTab].addresses && anomalies[activeTab].addresses.length > 0 && (
                  <div className="max-h-96 overflow-y-auto custom-scrollbar space-y-3">
                    {anomalies[activeTab].addresses && anomalies[activeTab].addresses.map((addr, index) => (
                      <div key={addr.address} className="flex items-center justify-between p-3 bg-gray-50 rounded-md hover:bg-gray-100 transition-colors">
                        <div className="flex items-center space-x-3">
                          <span className="w-6 h-6 bg-blue-100 text-blue-800 rounded-full flex items-center justify-center text-xs font-bold">
                            {index + 1}
                          </span>
                          <div className="min-w-0 flex-1">
                            <span className="font-mono text-sm text-gray-900 break-all select-all" title={addr.address}>
                              {addr.address}
                            </span>
                          </div>
                        </div>
                        <div className="flex items-center space-x-2 flex-shrink-0 ml-4">
                          <span className="bg-blue-100 text-blue-800 px-2 py-1 rounded-full text-xs font-medium whitespace-nowrap">
                            {addr.count} 交易
                          </span>
                          <button
                            onClick={() => copyToClipboard(addr.address)}
                            className="p-1.5 text-gray-400 hover:text-gray-600 hover:bg-gray-200 rounded transition-colors"
                            title="复制地址"
                          >
                            <svg className="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M8 16H6a2 2 0 01-2-2V6a2 2 0 012-2h8a2 2 0 012 2v2m-6 12h8a2 2 0 002-2v-8a2 2 0 00-2-2h-8a2 2 0 00-2 2v8a2 2 0 002 2z" />
                            </svg>
                          </button>
                        </div>
                      </div>
                    ))}
                  </div>
                )}

                {/* 如果既没有交易数据也没有地址数据 */}
                {(!anomalies[activeTab].transactions || anomalies[activeTab].transactions.length === 0) && 
                 (!anomalies[activeTab].addresses || anomalies[activeTab].addresses.length === 0) && (
                  <div className="text-center py-8 text-gray-500">
                    <p>该异常类型暂无详细数据</p>
                  </div>
                )}
              </div>
            )}
          </div>
        </div>
      )}
    </div>
  );
}
