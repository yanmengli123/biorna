"use client";

import { useEffect, useState } from "react";
import { useRouter } from "next/navigation";
import Link from "next/link";
import { useAuthStore } from "@/stores/authStore";
import { api } from "@/lib/api";
import { UserStats } from "@/types";
import { formatFileSize, getStatusColor, getStatusText, formatDate } from "@/lib/utils";

interface RecentAnalysis {
  id: string;
  name: string | null;
  analysis_type: string;
  status: string;
  progress: number | null;
  created_at: string;
}

export default function DashboardPage() {
  const router = useRouter();
  const { isAuthenticated, user } = useAuthStore();
  const [stats, setStats] = useState<UserStats | null>(null);
  const [recentAnalyses, setRecentAnalyses] = useState<RecentAnalysis[]>([]);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    if (!isAuthenticated) {
      router.push("/login");
      return;
    }

    const fetchData = async () => {
      try {
        const [statsData, analysesData] = await Promise.all([
          api.get<UserStats>("/api/users/stats"),
          api.get<RecentAnalysis[]>("/api/analyses", { limit: "5" }),
        ]);

        setStats(statsData);
        setRecentAnalyses(analysesData);
      } catch (error) {
        console.error("Failed to fetch dashboard data:", error);
      } finally {
        setLoading(false);
      }
    };

    fetchData();
  }, [isAuthenticated, router]);

  if (!isAuthenticated) {
    return null;
  }

  if (loading) {
    return (
      <div className="min-h-screen bg-background flex items-center justify-center">
        <div className="animate-pulse text-gray-400">加载中...</div>
      </div>
    );
  }

  return (
    <div className="min-h-screen bg-background">
      {/* 顶部导航 */}
      <nav className="border-b border-border bg-card">
        <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
          <div className="flex justify-between h-16">
            <div className="flex items-center">
              <Link href="/dashboard" className="text-xl font-bold text-emerald-400">
                BioRNA
              </Link>
            </div>
            <div className="flex items-center space-x-4">
              <span className="text-gray-400">{user?.username}</span>
              <button
                onClick={() => {
                  useAuthStore.getState().logout();
                  router.push("/login");
                }}
                className="text-gray-400 hover:text-white"
              >
                退出
              </button>
            </div>
          </div>
        </div>
      </nav>

      {/* 主内容 */}
      <main className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-8">
        <h1 className="text-2xl font-bold text-white mb-6">仪表盘</h1>

        {/* 统计卡片 */}
        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-6 mb-8">
          <div className="bg-card border border-border rounded-lg p-6">
            <div className="text-gray-400 text-sm">总分析数</div>
            <div className="text-3xl font-bold text-white mt-2">
              {stats?.total_analyses || 0}
            </div>
          </div>
          <div className="bg-card border border-border rounded-lg p-6">
            <div className="text-gray-400 text-sm">运行中</div>
            <div className="text-3xl font-bold text-blue-400 mt-2">
              {stats?.running_analyses || 0}
            </div>
          </div>
          <div className="bg-card border border-border rounded-lg p-6">
            <div className="text-gray-400 text-sm">已完成</div>
            <div className="text-3xl font-bold text-emerald-400 mt-2">
              {stats?.completed_analyses || 0}
            </div>
          </div>
          <div className="bg-card border border-border rounded-lg p-6">
            <div className="text-gray-400 text-sm">存储使用</div>
            <div className="text-3xl font-bold text-white mt-2">
              {formatFileSize(stats?.storage_used || 0)}
            </div>
            <div className="text-gray-500 text-sm mt-1">
              / {formatFileSize(stats?.storage_quota || 0)}
            </div>
          </div>
        </div>

        {/* 快速操作 */}
        <div className="grid grid-cols-1 md:grid-cols-3 gap-6 mb-8">
          <Link
            href="/projects"
            className="bg-card border border-border rounded-lg p-6 hover:border-emerald-500 transition-colors"
          >
            <div className="text-emerald-400 text-lg font-medium">项目管理</div>
            <div className="text-gray-400 text-sm mt-1">创建和管理分析项目</div>
          </Link>
          <Link
            href="/upload"
            className="bg-card border border-border rounded-lg p-6 hover:border-emerald-500 transition-colors"
          >
            <div className="text-emerald-400 text-lg font-medium">上传文件</div>
            <div className="text-gray-400 text-sm mt-1">上传 FASTQ 测序数据</div>
          </Link>
          <Link
            href="/analyze/new"
            className="bg-card border border-border rounded-lg p-6 hover:border-emerald-500 transition-colors"
          >
            <div className="text-emerald-400 text-lg font-medium">新建分析</div>
            <div className="text-gray-400 text-sm mt-1">创建 QC 或 K-mer 分析</div>
          </Link>
        </div>

        {/* 最近分析 */}
        <div className="bg-card border border-border rounded-lg">
          <div className="px-6 py-4 border-b border-border flex justify-between items-center">
            <h2 className="text-lg font-medium text-white">最近分析</h2>
            <Link href="/analyses" className="text-emerald-400 text-sm hover:text-emerald-300">
              查看全部
            </Link>
          </div>
          <div className="divide-y divide-border">
            {recentAnalyses.length === 0 ? (
              <div className="px-6 py-8 text-center text-gray-400">
                暂无分析记录
              </div>
            ) : (
              recentAnalyses.map((analysis) => (
                <Link
                  key={analysis.id}
                  href={`/analyze/${analysis.id}`}
                  className="px-6 py-4 flex items-center justify-between hover:bg-accent/50 transition-colors"
                >
                  <div>
                    <div className="text-white">
                      {analysis.name || `${analysis.analysis_type.toUpperCase()} 分析`}
                    </div>
                    <div className="text-gray-400 text-sm mt-1">
                      {formatDate(analysis.created_at)}
                    </div>
                  </div>
                  <div className="flex items-center space-x-4">
                    {analysis.status === "running" && analysis.progress !== null && (
                      <div className="w-24 bg-gray-700 rounded-full h-2">
                        <div
                          className="bg-emerald-500 h-2 rounded-full transition-all"
                          style={{ width: `${(analysis.progress * 100).toFixed(0)}%` }}
                        />
                      </div>
                    )}
                    <span className={`px-2 py-1 rounded text-xs ${getStatusColor(analysis.status)}`}>
                      {getStatusText(analysis.status)}
                    </span>
                  </div>
                </Link>
              ))
            )}
          </div>
        </div>
      </main>
    </div>
  );
}
