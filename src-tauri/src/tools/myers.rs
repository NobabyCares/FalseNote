/// 执行 Myers 差异算法（二维矩阵可视化版，无回溯）
pub fn myers_forward_search<T: PartialEq>(old: &[T], new: &[T]) {
    let n = old.len();
    let m = new.len();

    if n == 0 && m == 0 { println!("两个序列都为空"); return; }
    if n == 0 { println!("旧序列为空，需 {} 次插入", m); return; }
    if m == 0 { println!("新序列为空，需 {} 次删除", n); return; }

    let max_d = n + m;
    let offset = max_d; 
    // 二维矩阵：行是步数 d，列是对角线 k 映射后的索引
    let mut matrix = vec![vec![0usize; 2 * max_d + 1]; max_d + 1]; 

    // === 【特殊处理】d=0 是绝对起点，无需比较上一轮，直接从 (0,0) 开始滑行 ===
    let mut x = 0usize;
    let mut y = 0usize;
    while x < n && y < m && old[x] == new[y] {
        println!("  ✨ [d=0, k=0] 触发免费滑行，坐标推进到 ({}, {})", x, y);
        x += 1;
        y += 1;
    }
    let idx = (0 + offset as i32) as usize;
    matrix[0][idx] = x;
    println!("  🏁 [d=0, k=0] 最终停在 x={}, y={}", x, y);
    
    if x >= n && y >= m {
        println!("\n🎯 成功抵达终点 ({}, {})！总共消耗了 0 步编辑距离！", x, y);
        return;
    }

    // === 【常规探索】从 d=1 开始，才需要查阅上一轮的历史数据 ===
    for d in 1..=max_d {
        // 👇 【修复点】这里去掉了多余的 `(d={})`，只保留一个 `{}` 对应后面的 `d`
        println!("\n=== 开始探索第 {} 步 ===", d); 
        
        for k in (-(d as i32)..=d as i32).step_by(2) {
            let idx = (k + offset as i32) as usize;
            
            // 【决策】我是从左边的斜线(k-1)来的，还是从上边的斜线(k+1)来的？
            let mut x = if k == -(d as i32) || 
                           (k != d as i32 && matrix[d - 1][idx - 1] < matrix[d - 1][idx + 1]) {
                // 选了上边：相当于 Insert 操作，x 不变，继承上边的值
                println!("  📉 [d={}, k={}] 选择向下走一步 (Insert)", d, k);
                matrix[d - 1][idx + 1]      
            } else { 
                // 选了左边：相当于 Delete 操作，x 需要 +1
                println!("  ➡️ [d={}, k={}] 选择向右走一步 (Delete)", d, k);
                matrix[d - 1][idx - 1] + 1  
            };
            
            // 【定位】通过公式 y = x - k，算出我们在新序列中的位置 y
            let mut y = (x as i32 - k) as usize;
            
            // 【免费滑行】只要 old[x] == new[y]，就顺着对角线(x+1, y+1)一直滑
            while x < n && y < m && old[x] == new[y] {
                println!("  ✨ [d={}, k={}] 触发免费滑行，坐标推进到 ({}, {})", d, k, x, y);
                x += 1;
                y += 1;
            }
            
            // 【记录】把在这条斜线 k 上最终停下的 x 坐标记入矩阵
            matrix[d][idx] = x;
            println!("  🏁 [d={}, k={}] 最终停在 x={}, y={}", d, k, x, y);
            
            // 【胜利】如果到达了终点
            if x >= n && y >= m {
                println!("\n🎯 成功抵达终点 ({}, {})！总共消耗了 {} 步编辑距离！", x, y, d);
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_myers_walkthrough() {
        let old = vec!['A', 'B', 'C', 'D'];
        let new = vec!['A', 'v','X', 'C'];
        myers_forward_search(&old, &new);
    }
}
