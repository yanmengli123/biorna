"use client";

import { useEffect, useState } from "react";
import { useParams, useRouter } from "next/navigation";
import Link from "next/link";
import dynamic from "next/dynamic";
import { useAuthStore } from "@/stores/authStore";
import { api } from "@/lib/api";
import { Analysis } from "@/types";
import { formatDate, getStatusColor, getStatusText } from "@/lib/utils";

const ReactECharts = dynamic(() => import("echarts-for-react"), { ssr: false });

interface QcResult {
  id: string;
  analysis_id: string;
  total_reads: number;
  total_bases: number;
  gc_content: number;
  avg_read_length: number;
  n_content: number | null;
  quality_data: Record<string, { mean: number; median: number; q25: number; q75: number; min: number; max: number }>;
  created_at: string;
}

interface KmerResult {
  id: string;
  analysis_id: string;
  k_value: number;
  total_kmers: number;
  unique_kmers: number;
  top_kmers: Array<{ kmer: string; count: number }>;
  abundance_distribution: Record<string, number>;
  created_at: string;
}

export default function AnalysisDetailPage() {
  const params = useParams();
  const router = useRouter();
  const { isAuthenticated, user } = useAuthStore();
  const [analysis, setAnalysis] = useState<Analysis | null>(null);
  const [qcResult, setQcResult] = useState<QcResult | null>(null);
  const [kmerResult, setKmerResult] = useState<KmerResult | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const analysisId = params.id as string;

  useEffect(() => {
    if (!isAuthenticated) {
      router.push("/login");
      return;
    }

    const fetchData = async () => {
      try {
        const analysisData = await api.get<Analysis>(`/api/analyses/${analysisId}`);
        setAnalysis(analysisData);

        if (analysisData.status === "completed") {
          if (analysisData.analysis_type === "qc") {
            const qc = await api.get<QcResult>(`/api/analyses/${analysisId}/qc-result`);
            setQcResult(qc);
          } else if (analysisData.analysis_type === "kmer") {
            const kmer = await api.get<KmerResult>(`/api/analyses/${analysisId}/kmer-result`);
            setKmerResult(kmer);
          }
        }
      } catch (err: any) {
        setError(err.message || "加载失败");
      } finally {
        setLoading(false);
      }
    };

    fetchData();
  }, [isAuthenticated, router, analysisId]);

  if (!isAuthenticated) return null;

  if (loading) {
    return (
      <div className="min-h-screen bg-background flex items-center justify-center">
        <div className="animate-pulse text-gray-400">加载中...</div>
      </div>
    );
  }

  if (error || !analysis) {
    return (
      <div className="min-h-screen bg-background flex items-center justify-center">
        <div className="text-red-400">{error || "分析任务不存在"}</div>
      </div>
    );
  }

  const getQcChartOptions = () => {
    if (!qcResult) return {};

    const positions = Object.keys(qcResult.quality_data).map(Number).sort((a, b) => a - b);
    const means = positions.map((p) => qcResult.quality_data[p.toString()]?.mean || 0);
    const q25s = positions.map((p) => qcResult.quality_data[p.toString()]?.q25 || 0);
    const q75s = positions.map((p) => qcResult.quality_data[p.toString()]?.q75 || 0);

    return {
      title: { text: "Quality Score by Position", left: "center", textStyle: { color: "#fff" } },
      tooltip: { trigger: "axis" },
      legend: { data: ["Mean", "Q25", "Q75"], bottom: 0, textStyle: { color: "#999" } },
      xAxis: { type: "category", data: positions.map(String), name: "Position", axisLabel: { color: "#999" } },
      yAxis: { type: "value", name: "Quality Score", min: 0, max: 45, axisLabel: { color: "#999" } },
      series: [
        { name: "Mean", type: "line", data: means, smooth: true, lineStyle: { color: "#10b981" } },
        { name: "Q25", type: "line", data: q25s, smooth: true, lineStyle: { color: "#6366f1", type: "dashed" } },
        { name: "Q75", type: "line", data: q75s, smooth: true, lineStyle: { color: "#f59e0b", type: "dashed" } },
      ],
      backgroundColor: "transparent",
    };
  };

  const getKmerChartOptions = () => {
    if (!kmerResult) return {};

    const top20 = kmerResult.top_kmers.slice(0, 20);
    return {
      title: { text: `Top 20 K-mers (k=${kmerResult.k_value})`, left: "center", textStyle: { color: "#fff" } },
      tooltip: { trigger: "axis", axisPointer: { type: "shadow" } },
      xAxis: {
        type: "category",
        data: top20.map((k) => k.kmer),
        axisLabel: { color: "#999", rotate: 45, fontSize: 10 },
      },
      yAxis: { type: "value", name: "Count", axisLabel: { color: "#999" } },
      series: [
        {
          type: "bar",
          data: top20.map((k) => k.count),
          itemStyle: { color: "#10b981" },
        },
      ],
      backgroundColor: "transparent",
    };
  };

  const getAbundanceDistOptions = () => {
    if (!kmerResult) return {};

    const entries = Object.entries(kmerResult.abundance_distribution)
      .map(([k, v]) => ({ abundance: Number(k), frequency: v }))
      .filter((e) => e.abundance <= 100)
      .sort((a, b) => a.abundance - b.abundance);

    return {
      title: { text: "K-mer Abundance Distribution", left: "center", textStyle: { color: "#fff" } },
      tooltip: { trigger: "axis" },
      xAxis: {
        type: "category",
        data: entries.map((e) => String(e.abundance)),
        name: "Abundance",
        axisLabel: { color: "#999" },
      },
      yAxis: { type: "value", name: "Frequency", axisLabel: { color: "#999" } },
      series: [
        {
          type: "line",
          data: entries.map((e) => e.frequency),
          smooth: true,
          areaStyle: { color: "rgba(16, 185, 129, 0.3)" },
          lineStyle: { color: "#10b981" },
        },
      ],
      backgroundColor: "transparent",
    };
  };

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
              <Link href="/analyses" className="text-gray-400 hover:text-white">
                分析列表
              </Link>
              <span className="text-gray-500">/</span>
              <span className="text-white">{analysis.name || `${analysis.analysis_type.toUpperCase()} 分析`}</span>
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
        {/* 分析信息卡片 */}
        <div className="bg-card border border-border rounded-lg p-6 mb-6">
          <div className="flex justify-between items-start">
            <div>
              <h1 className="text-2xl font-bold text-white">
                {analysis.name || `${analysis.analysis_type.toUpperCase()} 分析`}
              </h1>
              <div className="flex items-center space-x-4 mt-2 text-sm text-gray-400">
                <span>类型: {analysis.analysis_type.toUpperCase()}</span>
                <span>创建时间: {formatDate(analysis.created_at)}</span>
                {analysis.completed_at && <span>完成时间: {formatDate(analysis.completed_at)}</span>}
              </div>
            </div>
            <span className={`px-3 py-1 rounded text-sm ${getStatusColor(analysis.status)}`}>
              {getStatusText(analysis.status)}
            </span>
          </div>

          {analysis.status === "running" && analysis.progress !== null && (
            <div className="mt-4">
              <div className="flex justify-between text-sm text-gray-400 mb-1">
                <span>{analysis.progress_message || "处理中..."}</span>
                <span>{(analysis.progress * 100).toFixed(0)}%</span>
              </div>
              <div className="w-full bg-gray-700 rounded-full h-2">
                <div
                  className="bg-emerald-500 h-2 rounded-full transition-all"
                  style={{ width: `${(analysis.progress * 100).toFixed(0)}%` }}
                />
              </div>
            </div>
          )}

          {analysis.error_message && (
            <div className="mt-4 p-4 bg-red-900/30 border border-red-800 rounded text-red-300 text-sm">
              {analysis.error_message}
            </div>
          )}
        </div>

        {/* QC 结果 */}
        {analysis.analysis_type === "qc" && analysis.status === "completed" && qcResult && (
          <>
            {/* 统计卡片 */}
            <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-5 gap-4 mb-6">
              <div className="bg-card border border-border rounded-lg p-4">
                <div className="text-gray-400 text-sm">Total Reads</div>
                <div className="text-2xl font-bold text-white mt-1">{qcResult.total_reads.toLocaleString()}</div>
              </div>
              <div className="bg-card border border-border rounded-lg p-4">
                <div className="text-gray-400 text-sm">Total Bases</div>
                <div className="text-2xl font-bold text-white mt-1">{qcResult.total_bases.toLocaleString()}</div>
              </div>
              <div className="bg-card border border-border rounded-lg p-4">
                <div className="text-gray-400 text-sm">GC Content</div>
                <div className="text-2xl font-bold text-emerald-400 mt-1">{(qcResult.gc_content * 100).toFixed(1)}%</div>
              </div>
              <div className="bg-card border border-border rounded-lg p-4">
                <div className="text-gray-400 text-sm">Avg Read Length</div>
                <div className="text-2xl font-bold text-white mt-1">{qcResult.avg_read_length.toFixed(0)} bp</div>
              </div>
              <div className="bg-card border border-border rounded-lg p-4">
                <div className="text-gray-400 text-sm">N Content</div>
                <div className="text-2xl font-bold text-white mt-1">
                  {qcResult.n_content !== null ? `${(qcResult.n_content * 100).toFixed(2)}%` : "N/A"}
                </div>
              </div>
            </div>

            {/* 质量图 */}
            <div className="bg-card border border-border rounded-lg p-6">
              <ReactECharts option={getQcChartOptions()} style={{ height: 400 }} />
            </div>
          </>
        )}

        {/* K-mer 结果 */}
        {analysis.analysis_type === "kmer" && analysis.status === "completed" && kmerResult && (
          <>
            {/* 统计卡片 */}
            <div className="grid grid-cols-1 md:grid-cols-3 gap-4 mb-6">
              <div className="bg-card border border-border rounded-lg p-4">
                <div className="text-gray-400 text-sm">K Value</div>
                <div className="text-2xl font-bold text-emerald-400 mt-1">{kmerResult.k_value}</div>
              </div>
              <div className="bg-card border border-border rounded-lg p-4">
                <div className="text-gray-400 text-sm">Total K-mers</div>
                <div className="text-2xl font-bold text-white mt-1">{kmerResult.total_kmers.toLocaleString()}</div>
              </div>
              <div className="bg-card border border-border rounded-lg p-4">
                <div className="text-gray-400 text-sm">Unique K-mers</div>
                <div className="text-2xl font-bold text-white mt-1">{kmerResult.unique_kmers.toLocaleString()}</div>
              </div>
            </div>

            {/* Top K-mers 图 */}
            <div className="bg-card border border-border rounded-lg p-6 mb-6">
              <ReactECharts option={getKmerChartOptions()} style={{ height: 400 }} />
            </div>

            {/* 丰度分布图 */}
            <div className="bg-card border border-border rounded-lg p-6">
              <ReactECharts option={getAbundanceDistOptions()} style={{ height: 400 }} />
            </div>
          </>
        )}

        {/* 等待/运行中提示 */}
        {(analysis.status === "pending" || analysis.status === "running") && (
          <div className="bg-card border border-border rounded-lg p-8 text-center">
            <div className="text-gray-400 text-lg">
              {analysis.status === "pending" ? "分析任务等待执行中..." : "分析任务执行中..."}
            </div>
            <div className="text-gray-500 text-sm mt-2">页面会自动刷新，或稍后查看结果</div>
          </div>
        )}
      </main>
    </div>
  );
}
