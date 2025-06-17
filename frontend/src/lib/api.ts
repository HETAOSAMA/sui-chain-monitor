interface ApiResponse<T> {
  success: boolean;
  data: T;
  message: string;
}

interface GasAnalysis {
  avg_gas_price: number;
  avg_gas_used: number;
  total_gas_fees: number;
  high_gas_transactions: number;
}

interface TransactionTypes {
  [key: string]: number;
}

interface TimeRange {
  start: string;
  end: string;
}

interface Analysis {
  total_count: number;
  success_rate: number;
  gas_analysis: GasAnalysis;
  transaction_types: TransactionTypes;
  unique_senders: number;
  top_senders: [string, number][];
  time_range: TimeRange;
}

interface Transaction {
  digest: string;
  sender: string;
  gas_cost: number | null;
  gas_price: number | null;
  object_changes_count: number | null;
}

interface AddressInfo {
  address: string;
  count: number;
}

interface Anomaly {
  anomaly_type: string;
  count: number;
  transactions: Transaction[] | null;
  addresses: AddressInfo[] | null;
}

interface Alert {
  type: string;
  count?: number;
  description: string;
  addresses: string[] | AddressInfo[];
}

interface Alerts {
  timestamp: string;
  alert_level: string;
  alerts: Alert[];
}

export interface AnalysisData {
  analysis: Analysis;
  anomalies: Anomaly[];
  alerts: Alerts;
}

// 根据环境动态配置API地址
const API_BASE_URL = process.env.NEXT_PUBLIC_API_BASE_URL || 'http://localhost:8080';

export type SortBy = 'time' | 'gas' | 'amount' | 'anomaly';

export async function fetchAnalysis(
  hours: number = 24,
  limit: number = 10,
  sortBy: SortBy = 'time'
): Promise<AnalysisData> {
  try {
    const params = new URLSearchParams({
      hours: hours.toString(),
      limit: limit.toString(),
      sort_by: sortBy
    });

    const response = await fetch(`${API_BASE_URL}/api/analysis?${params}`, {
      method: 'GET',
      headers: {
        'Content-Type': 'application/json',
      },
    });

    if (!response.ok) {
      throw new Error(`HTTP error! status: ${response.status}`);
    }

    const result: ApiResponse<AnalysisData> = await response.json();
    
    if (!result.success) {
      throw new Error(result.message || 'API request failed');
    }

    return result.data;
  } catch (error) {
    console.error('Failed to fetch analysis data:', error);
    throw error;
  }
}

export async function fetchAnomalies(
  limit: number = 10,
  hours: number = 24,
  sortBy: SortBy = 'anomaly'
): Promise<Anomaly[]> {
  try {
    const params = new URLSearchParams({
      limit: limit.toString(),
      hours: hours.toString(),
      sort_by: sortBy
    });

    const response = await fetch(`${API_BASE_URL}/api/anomalies?${params}`, {
      method: 'GET',
      headers: {
        'Content-Type': 'application/json',
      },
    });

    if (!response.ok) {
      throw new Error(`HTTP error! status: ${response.status}`);
    }

    const result: ApiResponse<Anomaly[]> = await response.json();
    
    if (!result.success) {
      throw new Error(result.message || 'API request failed');
    }

    return result.data;
  } catch (error) {
    console.error('Failed to fetch anomalies data:', error);
    throw error;
  }
}
