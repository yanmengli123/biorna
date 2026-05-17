"use client";

import { useEffect, useState } from "react";
import { useRouter } from "next/navigation";
import Link from "next/link";
import { useAuthStore } from "@/stores/authStore";
import { api } from "@/lib/api";
import { Analysis } from "@/types";
import { formatDate, getStatusColor, getStatusText } from "@/lib/utils";

export default function AnalysesPage() {
  const router = useRouter();
  const { isAuthenticated, user } = useAuthStore();
  const [analyses, setAnalyses] = useState<Analysis[]>([]);
  const [loading, setLoading] = useState(true);
  const [statusFilter, setStatusFilter] = useState<string>("");

  useEffect(() => {
    if (!isAuthenticated) {
      router.push("/login");
      return;
    }

    const fetchAnalyses = async () => {
      try {
        const params: Record<string, string> = { limit: "50" };
        if (statusFilter) params.status = statusFilter;

        const data = await api.get<Analysis[]>("/api/analyses", params);
        setAnalyses(data);
      } catch (error) {
        console.error("Failed to fetch analyses:", error);
      } finally {
        setLoading(false);
      }
    };

    fetchAnalyses();
  }, [isAuthenticated, router, statusFilter]);

  if (!isAuthenticated) return null;

  return (
    <div className="min-h-screen bg-background">
      {/* 顶部导航 */}
      <nav className="border-b border-border bg-card">
        <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
          <div className="flex justify-between h-16">
            <div className="flex items-center space-x-4">
              <Link href="/dashboard" className="text-xl font-bold text-emerald-400">
                BioRNA
              </Link>
              <span className="text-gray-500">/</span>
              <span className="text-white">分析列表</span>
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
        <div className="flex justify-between items-center mb-6">
          <h1 className="text-2xl font-bold text-white">分析任务</h1>
          <Link
            href="/analyze/new"
            className="px-4 py-2 bg-emerald-600 text-white rounded hover:bg-emerald-700"
          >
            新建分析
          </Link>
        </div>

        {/* 状态筛选 */}
        <div className="flex space-x-2 mb-6">
          {[
            { value: "", label: "全部" },
            { value: "pending", label: "等待中" },
            { value: "running", label: "运行中" },
            { value: "completed", label: "已完成" },
            { value: "failed", label: "失败" },
          ].map((filter) => (
            <button
              key={filter.value}
              onClick={() => setStatusFilter(filter.value)}
              className={`px-3 py-1 rounded text-sm ${
                statusFilter === filter.value
                  ? "bg-emerald-600 text-white"
                  : "bg-card border border-border text-gray-400 hover:text-white"
              }`}
            >
              {filter.label}
            </button>
          ))}
        </div>

        {/* 分析列表 */}
        {loading ? (
          <div className="text-center text-gray-400 py-8">加载中...</div>
        ) : analyses.length === 0 ? (
          <div className="bg-card border border-border rounded-lg p-8 text-center text-gray-400">
            暂无分析记录
          </div>
        ) : (
          <div className="bg-card border border-border rounded-lg divide-y divide-border">
            {analyses.map((analysis) => (
              <Link
                key={analysis.id}
                href={`/analyze/${analysis.id}`}
                className="px-6 py-4 flex items-center justify-between hover:bg-accent/50 transition-colors"
              >
                <div className="flex-1">
                  <div className="flex items-center space-x-3">
                    <span className="text-white font-medium">
                      {analysis.name || `${analysis.analysis_type.toUpperCase()} 分析`}
                    </span>
                    <span className="px-2 py-0.5 rounded text-xs bg-gray-700 text-gray-300">
                      {analysis.analysis_type.toUpperCase()}
                    </span>
                  </div>
                  <div className="text-gray-400 text-sm mt-1">
                    {formatDate(analysis.created_at)}
                    {analysis.completed_at && ` - 完成于 ${formatDate(analysis.completed_at)}`}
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
            ))}
          </div>
        )}
      </main>
    </div>
  );
}
