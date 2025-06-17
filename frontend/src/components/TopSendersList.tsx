'use client';

interface TopSender {
  address: string;
  count: number;
}

interface TopSendersListProps {
  topSenders: (string | number)[][];
}

export default function TopSendersList({ topSenders }: TopSendersListProps) {
  const formatAddress = (address: string) => {
    if (address.length <= 10) return address;
    return `${address.slice(0, 8)}...${address.slice(-6)}`;
  };

  const maxCount = Math.max(...topSenders.map(([, count]) => count as number));

  return (
    <div className="bg-white rounded-lg shadow-sm border border-gray-200 p-6">
      <h3 className="text-lg font-semibold text-gray-900 mb-4">Top 发送者排行榜</h3>
      
      <div className="space-y-3">
        {topSenders.map(([address, count], index) => (
          <div key={address as string} className="flex items-center space-x-3">
            {/* 排名 */}
            <div className={`w-6 h-6 rounded-full flex items-center justify-center text-xs font-bold ${
              index === 0 ? 'bg-yellow-400 text-yellow-900' :
              index === 1 ? 'bg-gray-300 text-gray-700' :
              index === 2 ? 'bg-orange-300 text-orange-900' :
              'bg-gray-100 text-gray-600'
            }`}>
              {index + 1}
            </div>

            {/* 地址和进度条 */}
            <div className="flex-1">
              <div className="flex items-center justify-between mb-1">
                <span className="text-sm font-mono text-gray-700">
                  {formatAddress(address as string)}
                </span>
                <span className="text-sm font-semibold text-gray-900">
                  {count}
                </span>
              </div>
              
              {/* 进度条 */}
              <div className="w-full bg-gray-200 rounded-full h-2">
                <div
                  className={`h-2 rounded-full transition-all duration-300 ${
                    index === 0 ? 'bg-blue-500' :
                    index === 1 ? 'bg-green-500' :
                    index === 2 ? 'bg-orange-500' :
                    'bg-gray-400'
                  }`}
                  style={{ width: `${((count as number) / maxCount) * 100}%` }}
                ></div>
              </div>
            </div>

            {/* 复制按钮 */}
            <button
              onClick={() => navigator.clipboard?.writeText(address as string)}
              className="p-1 text-gray-400 hover:text-gray-600 transition-colors"
              title="复制地址"
            >
              📋
            </button>
          </div>
        ))}
      </div>

      {/* 统计信息 */}
      <div className="mt-6 pt-4 border-t border-gray-200">
        <div className="flex justify-between text-sm text-gray-600">
          <span>总交易数:</span>
          <span className="font-semibold">
            {topSenders.reduce((sum, [, count]) => sum + (count as number), 0)}
          </span>
        </div>
        <div className="flex justify-between text-sm text-gray-600 mt-1">
          <span>活跃地址:</span>
          <span className="font-semibold">{topSenders.length}</span>
        </div>
      </div>
    </div>
  );
}
