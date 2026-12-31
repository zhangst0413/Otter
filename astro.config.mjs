// @ts-check
import { defineConfig } from 'astro/config';
import starlight from '@astrojs/starlight';

// https://astro.build/config
export default defineConfig({
	site: 'https://zhangst0413.github.io',
	base: '/Otter/',
	integrations: [
		starlight({
			title: 'Otter',
			description: 'Otter 是一个 AI 知识汇总项目',
			logo: {
				src: './src/assets/Otter_logo-280.webp',
				alt: 'Otter logo',
			},
			favicon: '/favicon.png',
			customCss: ['./src/styles/custom.css'],
			locales: {
				root: {
					label: '简体中文',
					lang: 'zh-CN',
				},
			},
			editLink: {
				baseUrl: 'https://github.com/zhangst0413/Otter/edit/main/',
			},
			social: [
				{ icon: 'github', label: 'GitHub', href: 'https://github.com/zhangst0413/Otter' },
				{ icon: 'external', label: 'B 站', href: 'https://space.bilibili.com/28606893' },
			],
			sidebar: [
				{ label: 'otter', link: '/' },
				{
					label: '模型部署',
					items: ['llama-cpp', 'sd-cpp', 'onnxruntime'],
				},
				{
					label: '模型训练',
					items: ['transformers', 'sklearn'],
				},
				{
					label: 'AI 工具',
					items: ['pi-sdk', 'markitdown'],
				},
				{
					label: '桌面自动化',
					items: ['playwright', 'pyautogui'],
				},
				{
					label: '开发环境',
					items: ['python', 'rust', 'go', 'git'],
				},
				{
					label: '文档工具',
					items: ['mdbook', 'starlight'],
				},
			],
		}),
	],
});
