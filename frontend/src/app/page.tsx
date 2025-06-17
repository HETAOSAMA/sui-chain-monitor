'use client';

import React, { useState, useEffect } from 'react';
import StatCard from '@/components/StatCard';
import AlertPanel from '@/components/AlertPanel';
import GasAnalysisChart from '@/components/GasAnalysisChart';
import TransactionTypesChart from '@/components/TransactionTypesChart';
import TopSendersList from '@/components/TopSendersList';
import AnomalyDetails from '@/components/AnomalyDetails';
import { fetchAnalysis, type AnalysisData, type SortBy } from '@/lib/api';

// 加载状态组件
const LoadingSpinner = () => (
  <div className="flex items-center justify-center min-h-screen">
    <div className="animate-spin rounded-full h-32 w-32 border-b-2 border-blue-600"></div>
  </div>
);

// 错误状态组件
const ErrorMessage = ({ error, onRetry }: { error: string; onRetry: () => void }) => (
  <div className="flex items-center justify-center min-h-screen">
    <div className="text-center">
      <div className="text-red-600 mb-4">
        <svg className="mx-auto h-12 w-12" fill="none" viewBox="0 0 24 24" stroke="currentColor">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 8v4m0 4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z" />
        </svg>
      </div>
      <h3 className="text-lg font-medium text-gray-900 mb-2">加载失败</h3>
      <p className="text-gray-500 mb-4">{error}</p>
      <button
        onClick={onRetry}
        className="bg-blue-600 text-white px-4 py-2 rounded hover:bg-blue-700"
      >
        重试
      </button>
    </div>
  </div>
);

// 排序说明组件
const SortingTooltip = () => (
  <div className="text-xs text-gray-500 mt-2 p-3 bg-gray-50 rounded border">
    <div className="font-medium mb-2">排序说明:</div>
    <div className="space-y-1">
      <div>⏰ <strong>按时间</strong>: 显示最新的交易</div>
      <div>⛽ <strong>按Gas费用</strong>: 显示Gas费用最高的交易</div>
      <div>💰 <strong>按交易金额</strong>: 显示交易金额最大的交易</div>
      <div>⚠️ <strong>按异常程度</strong>: 显示最可能异常的交易</div>
    </div>
  </div>
);

export default function Home() {
  const [data, setData] = useState<AnalysisData | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [sortBy, setSortBy] = useState<SortBy>('time');
  const [limit, setLimit] = useState(10);

  const loadData = async () => {
    try {
      setLoading(true);
      setError(null);
      const analysisData = await fetchAnalysis(24, limit, sortBy); // 使用新的参数
      setData(analysisData);
    } catch (err) {
      setError(err instanceof Error ? err.message : '加载数据时发生未知错误');
      console.error('Failed to load data:', err);
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    loadData();
  }, [sortBy, limit]); // 当排序或限制变化时重新加载数据

  // 显示加载状态
  if (loading) {
    return <LoadingSpinner />;
  }

  // 显示错误状态
  if (error) {
    return <ErrorMessage error={error} onRetry={loadData} />;
  }

  // 如果没有数据，显示空状态
  if (!data) {
    return (
      <div className="flex items-center justify-center min-h-screen">
        <div className="text-center">
          <h3 className="text-lg font-medium text-gray-900 mb-2">暂无数据</h3>
          <p className="text-gray-500 mb-4">请稍后再试或检查后端服务状态</p>
          <button
            onClick={loadData}
            className="bg-blue-600 text-white px-4 py-2 rounded hover:bg-blue-700"
          >
            重新加载
          </button>
        </div>
      </div>
    );
  }

  const { analysis, anomalies, alerts } = data;

  return (
    <div className="min-h-screen bg-gray-50">
      {/* 页面头部 */}
      <div className="bg-white shadow-sm border-b border-gray-200">
        <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
          <div className="flex items-center justify-between h-16">
            <div className="flex items-center space-x-3">
              <div className="text-2xl">⛓️</div>
              <div>
                <h1 className="text-2xl font-bold text-gray-900">Sui Chain Monitor</h1>
                <p className="text-sm text-gray-500">
                  分析 {analysis?.total_count || 0} 条交易 · 24小时内 · 
                  {sortBy === 'time' && ' 最新'}
                  {sortBy === 'gas' && ' 高Gas费用'}
                  {sortBy === 'amount' && ' 大额交易'}
                  {sortBy === 'anomaly' && ' 异常交易'}
                </p>
              </div>
            </div>
            <div className="flex items-center space-x-4">
              <span className="text-sm text-gray-500">
                最后更新: {new Date().toLocaleTimeString('zh-CN')}
              </span>
              
              {/* 排序选择器 */}
              <select
                value={sortBy}
                onChange={(e) => setSortBy(e.target.value as SortBy)}
                className="text-sm border border-gray-300 rounded px-3 py-1.5 bg-white focus:outline-none focus:ring-2 focus:ring-blue-500"
                disabled={loading}
              >
                <option value="time">⏰ 按时间排序</option>
                <option value="gas">⛽ 按Gas费用排序</option>
                <option value="amount">💰 按交易金额排序</option>
                <option value="anomaly">⚠️ 按异常程度排序</option>
              </select>

              {/* 数量选择器 */}
              <select
                value={limit}
                onChange={(e) => setLimit(parseInt(e.target.value))}
                className="text-sm border border-gray-300 rounded px-3 py-1.5 bg-white focus:outline-none focus:ring-2 focus:ring-blue-500"
                disabled={loading}
              >
                <option value={50}>前50条</option>
                <option value={100}>前100条</option>
                <option value={500}>前500条</option>
                <option value={1000}>前1000条</option>
              </select>

              <button
                onClick={loadData}
                disabled={loading}
                className="bg-blue-600 text-white px-3 py-1.5 text-sm rounded hover:bg-blue-700 disabled:opacity-50 disabled:cursor-not-allowed flex items-center space-x-2"
              >
                <svg className={`w-4 h-4 ${loading ? 'animate-spin' : ''}`} fill="none" viewBox="0 0 24 24" stroke="currentColor">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15" />
                </svg>
                <span>{loading ? '刷新中...' : '刷新'}</span>
              </button>
            </div>
          </div>
        </div>
      </div>

      <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-8">
        {/* 当前过滤状态信息条 */}
        <div className="bg-blue-50 border border-blue-200 rounded-lg p-4 mb-6">
          <div className="flex items-center justify-between">
            <div className="flex items-center space-x-4 text-sm text-blue-800">
              <span className="font-medium">当前设置:</span>
              <span className="flex items-center space-x-1">
                <span>📊</span>
                <span>显示 {limit} 条数据</span>
              </span>
              <span className="flex items-center space-x-1">
                <span>📅</span>
                <span>24小时内</span>
              </span>
              <span className="flex items-center space-x-1">
                {sortBy === 'time' && <span>⏰</span>}
                {sortBy === 'gas' && <span>⛽</span>}
                {sortBy === 'amount' && <span>💰</span>}
                {sortBy === 'anomaly' && <span>⚠️</span>}
                <span>
                  {sortBy === 'time' && '按时间排序'}
                  {sortBy === 'gas' && '按Gas费用排序'}
                  {sortBy === 'amount' && '按交易金额排序'}
                  {sortBy === 'anomaly' && '按异常程度排序'}
                </span>
              </span>
            </div>
            <div className="text-xs text-blue-600">
              数据实时更新
            </div>
          </div>
        </div>

        {/* 排序说明 */}
        <SortingTooltip />

        {/* 概览统计卡片 */}
        {/* <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-6 mb-8">
          <StatCard
            title="总交易数"
            value={analysis.total_count}
            icon="📊"
            trend="+2.5%"
            trendDirection="up"
          />
          <StatCard
            title="成功率"
            value={`${analysis.success_rate}%`}
            icon="✅"
            trend="稳定"
            trendDirection="neutral"
          />
          <StatCard
            title="独特发送者"
            value={analysis.unique_senders}
            icon="👥"
            trend="+5 新增"
            trendDirection="up"
          />
          <StatCard
            title="平均Gas价格"
            value={analysis.gas_analysis.avg_gas_price}
            icon="⛽"
            trend="-3.2%"
            trendDirection="down"
          />
        </div> */}

        {/* 告警面板 */}
        <div className="mb-8">
          <AlertPanel
            alertLevel={alerts.alert_level}
            alerts={alerts.alerts}
            timestamp={alerts.timestamp}
          />
        </div>

        {/* 主要数据分析区域 */}
        <div className="grid grid-cols-1 lg:grid-cols-2 gap-8 mb-8">
          {/* Gas分析图表 */}
          <GasAnalysisChart
            avgGasPrice={analysis.gas_analysis.avg_gas_price}
            avgGasUsed={analysis.gas_analysis.avg_gas_used}
            totalGasFees={analysis.gas_analysis.total_gas_fees}
            highGasTransactions={analysis.gas_analysis.high_gas_transactions}
          />

          {/* 交易类型分布图表 */}
          <TransactionTypesChart data={analysis.transaction_types} />
        </div>

        {/* 底部数据区域 */}
        <div className="grid grid-cols-1 lg:grid-cols-2 gap-8">
          {/* Top发送者列表 */}
          <TopSendersList topSenders={analysis.top_senders} />

          {/* 异常交易详情 */}
          <AnomalyDetails anomalies={anomalies} />
        </div>

        {/* 时间范围信息 */}
        {/* <div className="mt-8 bg-white rounded-lg shadow-sm border border-gray-200 p-4">
          <div className="flex items-center justify-between text-sm text-gray-600">
            <span>分析时间段:</span>
            <span>
              {new Date(analysis.time_range.start).toLocaleString('zh-CN')} - 
              {new Date(analysis.time_range.end).toLocaleString('zh-CN')}
            </span>
          </div>
        </div> */}
      </div>
    </div>
  );
}
