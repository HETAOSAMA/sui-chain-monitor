'use client';

import { useState } from 'react';

interface Alert {
  type: string;
  count?: number;
  description: string;
  addresses: string[] | { address: string; count: number }[];
}

interface AlertPanelProps {
  alertLevel: string;
  alerts: Alert[];
  timestamp: string;
}

export default function AlertPanel({ alertLevel, alerts, timestamp }: AlertPanelProps) {
  const [copiedAddress, setCopiedAddress] = useState<string | null>(null);

  const getAlertLevelColor = () => {
    switch (alertLevel) {
      case 'critical': return 'bg-red-50 border-red-200 text-red-800';
      case 'warning': return 'bg-orange-50 border-orange-200 text-orange-800';
      case 'info': return 'bg-blue-50 border-blue-200 text-blue-800';
      default: return 'bg-gray-50 border-gray-200 text-gray-800';
    }
  };

  const getAlertIcon = () => {
    switch (alertLevel) {
      case 'critical': return '🚨';
      case 'warning': return '⚠️';
      case 'info': return 'ℹ️';
      default: return '📋';
    }
  };

  const copyToClipboard = async (address: string) => {
    try {
      await navigator.clipboard.writeText(address);
      setCopiedAddress(address);
      setTimeout(() => setCopiedAddress(null), 2000);
    } catch (err) {
      console.error('Failed to copy address:', err);
    }
  };

  return (
    <div className={`rounded-lg border p-6 ${getAlertLevelColor()}`}>
      <div className="flex items-center justify-between mb-4">
        <div className="flex items-center space-x-2">
          <span className="text-2xl">{getAlertIcon()}</span>
          <h3 className="text-lg font-semibold">
            系统告警 - {alertLevel.charAt(0).toUpperCase() + alertLevel.slice(1)}
          </h3>
        </div>
        <span className="text-sm opacity-75">
          {new Date(timestamp).toLocaleString('zh-CN')}
        </span>
      </div>

      <div className="space-y-4">
        {alerts.map((alert, index) => (
          <div key={index} className="bg-white bg-opacity-60 rounded-md p-4">
            <div className="flex items-center justify-between mb-2">
              <h4 className="font-medium">{alert.type}</h4>
              {alert.count && (
                <span className="bg-white bg-opacity-80 px-2 py-1 rounded-full text-sm font-medium">
                  {alert.count}
                </span>
              )}
            </div>
            <p className="text-sm mb-3">{alert.description}</p>
            
            {alert.addresses && alert.addresses.length > 0 && (
              <div className="space-y-2">
                <div className="flex items-center justify-between">
                  <p className="text-sm font-medium">相关地址:</p>
                  <span className="text-xs text-gray-500">
                    {alert.addresses.length} 个地址
                  </span>
                </div>
                <div className="max-h-48 overflow-y-auto space-y-2 pr-2 custom-scrollbar">
                  {alert.addresses.map((addr, addrIndex) => {
                    const address = typeof addr === 'string' ? addr : addr.address;
                    const count = typeof addr === 'object' ? addr.count : undefined;
                    
                    return (
                      <div
                        key={addrIndex}
                        className="bg-white bg-opacity-80 p-2.5 rounded-md border border-gray-200 hover:bg-opacity-100 transition-all"
                      >
                        <div className="flex items-center justify-between">
                          <div className="flex-1 min-w-0">
                            <div className="flex items-center space-x-2">
                              <span className="font-mono text-xs break-all select-all text-gray-700">
                                {address}
                              </span>
                              {count && (
                                <span className="bg-blue-100 text-blue-700 px-2 py-1 rounded-full text-xs font-medium whitespace-nowrap">
                                  {count} 次
                                </span>
                              )}
                            </div>
                          </div>
                          <button
                            onClick={() => copyToClipboard(address)}
                            className="ml-2 p-1.5 hover:bg-gray-200 rounded transition-colors flex-shrink-0"
                            title="复制地址"
                          >
                            {copiedAddress === address ? (
                              <svg className="w-4 h-4 text-green-600" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M5 13l4 4L19 7" />
                              </svg>
                            ) : (
                              <svg className="w-4 h-4 text-gray-500" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M8 16H6a2 2 0 01-2-2V6a2 2 0 012-2h8a2 2 0 012 2v2m-6 12h8a2 2 0 002-2v-8a2 2 0 00-2-2h-8a2 2 0 00-2 2v8a2 2 0 002 2z" />
                              </svg>
                            )}
                          </button>
                        </div>
                      </div>
                    );
                  })}
                </div>
              </div>
            )}
          </div>
        ))}
      </div>
    </div>
  );
}
