// 测试提示词模板功能的脚本
// 这个脚本可以在浏览器控制台中运行来测试功能

async function testPromptTemplate() {
    try {
        console.log('开始测试提示词模板功能...');
        
        // 1. 获取所有模板
        console.log('1. 获取所有模板...');
        const templates = await window.__TAURI__.invoke('get_prompt_templates');
        console.log('当前模板:', templates);
        
        // 2. 添加一个测试模板
        console.log('2. 添加测试模板...');
        const testTemplate = {
            name: '测试模板',
            template: '这是一个测试提示词模板，包含行业分类和新闻类型分析。'
        };
        
        const addResult = await window.__TAURI__.invoke('add_prompt_template', { template: testTemplate });
        console.log('添加结果:', addResult);
        
        // 3. 再次获取所有模板
        console.log('3. 再次获取所有模板...');
        const updatedTemplates = await window.__TAURI__.invoke('get_prompt_templates');
        console.log('更新后的模板:', updatedTemplates);
        
        // 4. 设置默认模板
        if (updatedTemplates.length > 0) {
            console.log('4. 设置默认模板...');
            const defaultResult = await window.__TAURI__.invoke('set_default_prompt_template', { 
                id: updatedTemplates[0].id 
            });
            console.log('设置默认结果:', defaultResult);
        }
        
        // 5. 获取默认模板
        console.log('5. 获取默认模板...');
        const defaultTemplate = await window.__TAURI__.invoke('get_default_prompt_template');
        console.log('默认模板:', defaultTemplate);
        
        console.log('测试完成！');
        
    } catch (error) {
        console.error('测试失败:', error);
    }
}

// 运行测试
testPromptTemplate();
