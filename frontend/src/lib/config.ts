// 环境配置检查工具
export const getApiConfig = () => {
  const apiUrl = process.env.NEXT_PUBLIC_API_BASE_URL || 'http://localhost:8080';
  const isDevelopment = process.env.NODE_ENV === 'development';
  const isProduction = process.env.NODE_ENV === 'production';

  console.log('🔧 API Configuration:', {
    apiUrl,
    isDevelopment,
    isProduction,
    environment: process.env.NODE_ENV
  });

  return {
    apiUrl,
    isDevelopment,
    isProduction
  };
};

// 健康检查函数
export const checkApiHealth = async (apiUrl: string): Promise<boolean> => {
  try {
    const response = await fetch(`${apiUrl}/health`, {
      method: 'GET',
      headers: {
        'Content-Type': 'application/json',
      },
    });
    return response.ok;
  } catch (error) {
    console.error('❌ API health check failed:', error);
    return false;
  }
};
