"use client";

import { useState } from "react";
import { useRouter } from "next/navigation";
import Link from "next/link";
import { useAuthStore } from "@/stores/authStore";
import { api } from "@/lib/api";

export default function LoginPage() {
  const router = useRouter();
  const { setTokens, setUser } = useAuthStore();
  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
  const [error, setError] = useState("");
  const [loading, setLoading] = useState(false);

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setError("");
    setLoading(true);

    try {
      const data = await api.post<{
        access_token: string;
        refresh_token: string;
      }>("/api/auth/login", { email, password });

      setTokens(data.access_token, data.refresh_token);

      const user = await api.get<{
        id: string;
        email: string;
        username: string;
        role: string;
      }>("/api/users/me");

      setUser(user);
      router.push("/dashboard");
    } catch (err: unknown) {
      const error = err as { error?: string };
      setError(error.error || "登录失败，请检查邮箱和密码");
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="min-h-screen flex">
      {/* 左侧品牌展示 */}
      <div className="hidden lg:flex lg:w-1/2 bg-gradient-to-br from-emerald-500/20 to-purple-500/20 items-center justify-center">
        <div className="text-center space-y-6">
          <div className="text-6xl font-bold text-emerald-400">BioRNA</div>
          <p className="text-xl text-gray-300 max-w-md">
            基于 Rust 的高性能生物信息学转录组分析平台
          </p>
          <div className="flex justify-center gap-4 text-sm text-gray-400">
            <span>⚡ 极速分析</span>
            <span>📊 实时可视化</span>
            <span>🔒 安全可靠</span>
          </div>
        </div>
      </div>

      {/* 右侧登录表单 */}
      <div className="flex-1 flex items-center justify-center p-8">
        <div className="w-full max-w-md space-y-8">
          <div className="text-center lg:hidden">
            <h1 className="text-3xl font-bold text-emerald-400">BioRNA</h1>
            <p className="mt-2 text-gray-400">转录组分析平台</p>
          </div>

          <div>
            <h2 className="text-2xl font-bold text-white">登录</h2>
            <p className="mt-2 text-gray-400">欢迎回来，请输入您的凭据</p>
          </div>

          {error && (
            <div className="bg-red-500/10 border border-red-500/50 text-red-400 px-4 py-3 rounded-lg">
              {error}
            </div>
          )}

          <form onSubmit={handleSubmit} className="space-y-6">
            <div>
              <label htmlFor="email" className="block text-sm font-medium text-gray-300">
                邮箱
              </label>
              <input
                id="email"
                type="email"
                value={email}
                onChange={(e) => setEmail(e.target.value)}
                required
                className="mt-1 block w-full px-4 py-3 bg-background border border-border rounded-lg text-white focus:outline-none focus:border-emerald-500 transition-colors"
                placeholder="your@email.com"
              />
            </div>

            <div>
              <label htmlFor="password" className="block text-sm font-medium text-gray-300">
                密码
              </label>
              <input
                id="password"
                type="password"
                value={password}
                onChange={(e) => setPassword(e.target.value)}
                required
                className="mt-1 block w-full px-4 py-3 bg-background border border-border rounded-lg text-white focus:outline-none focus:border-emerald-500 transition-colors"
                placeholder="••••••••"
              />
            </div>

            <button
              type="submit"
              disabled={loading}
              className="w-full py-3 px-4 bg-emerald-500 hover:bg-emerald-600 text-white font-medium rounded-lg transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
            >
              {loading ? "登录中..." : "登录"}
            </button>
          </form>

          <p className="text-center text-gray-400">
            还没有账户？{" "}
            <Link href="/register" className="text-emerald-400 hover:text-emerald-300">
              立即注册
            </Link>
          </p>
        </div>
      </div>
    </div>
  );
}
