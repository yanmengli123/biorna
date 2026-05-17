"use client";

import { useState } from "react";
import { useRouter } from "next/navigation";
import Link from "next/link";
import { api } from "@/lib/api";

export default function RegisterPage() {
  const router = useRouter();
  const [form, setForm] = useState({
    email: "",
    username: "",
    password: "",
    confirmPassword: "",
    display_name: "",
    institution: "",
  });
  const [error, setError] = useState("");
  const [loading, setLoading] = useState(false);

  const handleChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    setForm({ ...form, [e.target.name]: e.target.value });
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setError("");

    if (form.password !== form.confirmPassword) {
      setError("两次输入的密码不一致");
      return;
    }

    if (form.password.length < 8) {
      setError("密码长度必须至少 8 位");
      return;
    }

    if (form.username.length < 3 || form.username.length > 50) {
      setError("用户名长度必须在 3-50 之间");
      return;
    }

    setLoading(true);

    try {
      await api.post("/api/auth/register", {
        email: form.email,
        username: form.username,
        password: form.password,
        display_name: form.display_name || null,
        institution: form.institution || null,
      });

      router.push("/login?registered=true");
    } catch (err: unknown) {
      const error = err as { error?: string };
      setError(error.error || "注册失败，请稍后重试");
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
        </div>
      </div>

      {/* 右侧注册表单 */}
      <div className="flex-1 flex items-center justify-center p-8">
        <div className="w-full max-w-md space-y-8">
          <div className="text-center lg:hidden">
            <h1 className="text-3xl font-bold text-emerald-400">BioRNA</h1>
          </div>

          <div>
            <h2 className="text-2xl font-bold text-white">创建账户</h2>
            <p className="mt-2 text-gray-400">开始使用 BioRNA 平台</p>
          </div>

          {error && (
            <div className="bg-red-500/10 border border-red-500/50 text-red-400 px-4 py-3 rounded-lg">
              {error}
            </div>
          )}

          <form onSubmit={handleSubmit} className="space-y-4">
            <div>
              <label htmlFor="email" className="block text-sm font-medium text-gray-300">
                邮箱 <span className="text-red-400">*</span>
              </label>
              <input
                id="email"
                name="email"
                type="email"
                value={form.email}
                onChange={handleChange}
                required
                className="mt-1 block w-full px-4 py-3 bg-background border border-border rounded-lg text-white focus:outline-none focus:border-emerald-500 transition-colors"
                placeholder="your@email.com"
              />
            </div>

            <div>
              <label htmlFor="username" className="block text-sm font-medium text-gray-300">
                用户名 <span className="text-red-400">*</span>
              </label>
              <input
                id="username"
                name="username"
                type="text"
                value={form.username}
                onChange={handleChange}
                required
                className="mt-1 block w-full px-4 py-3 bg-background border border-border rounded-lg text-white focus:outline-none focus:border-emerald-500 transition-colors"
                placeholder="3-50 个字符"
              />
            </div>

            <div>
              <label htmlFor="password" className="block text-sm font-medium text-gray-300">
                密码 <span className="text-red-400">*</span>
              </label>
              <input
                id="password"
                name="password"
                type="password"
                value={form.password}
                onChange={handleChange}
                required
                className="mt-1 block w-full px-4 py-3 bg-background border border-border rounded-lg text-white focus:outline-none focus:border-emerald-500 transition-colors"
                placeholder="至少 8 位"
              />
            </div>

            <div>
              <label htmlFor="confirmPassword" className="block text-sm font-medium text-gray-300">
                确认密码 <span className="text-red-400">*</span>
              </label>
              <input
                id="confirmPassword"
                name="confirmPassword"
                type="password"
                value={form.confirmPassword}
                onChange={handleChange}
                required
                className="mt-1 block w-full px-4 py-3 bg-background border border-border rounded-lg text-white focus:outline-none focus:border-emerald-500 transition-colors"
                placeholder="再次输入密码"
              />
            </div>

            <div>
              <label htmlFor="display_name" className="block text-sm font-medium text-gray-300">
                显示名称
              </label>
              <input
                id="display_name"
                name="display_name"
                type="text"
                value={form.display_name}
                onChange={handleChange}
                className="mt-1 block w-full px-4 py-3 bg-background border border-border rounded-lg text-white focus:outline-none focus:border-emerald-500 transition-colors"
                placeholder="可选"
              />
            </div>

            <div>
              <label htmlFor="institution" className="block text-sm font-medium text-gray-300">
                机构
              </label>
              <input
                id="institution"
                name="institution"
                type="text"
                value={form.institution}
                onChange={handleChange}
                className="mt-1 block w-full px-4 py-3 bg-background border border-border rounded-lg text-white focus:outline-none focus:border-emerald-500 transition-colors"
                placeholder="可选"
              />
            </div>

            <button
              type="submit"
              disabled={loading}
              className="w-full py-3 px-4 bg-emerald-500 hover:bg-emerald-600 text-white font-medium rounded-lg transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
            >
              {loading ? "注册中..." : "注册"}
            </button>
          </form>

          <p className="text-center text-gray-400">
            已有账户？{" "}
            <Link href="/login" className="text-emerald-400 hover:text-emerald-300">
              立即登录
            </Link>
          </p>
        </div>
      </div>
    </div>
  );
}
