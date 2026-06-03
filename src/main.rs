mod text;

/// Функция для создания правильно последовательности операторов рождения/уничтожения
/// На вход принимает структуру вида [(k,[p0, n0, p1, n1, ...])]
/// где k - множитель перед последовательностью, а Pi, ni - степени операторов
/// Возвращает строку вида [(k1,[p1, n1]), (k2,[p2, n2]), (k3,[p3, n3]), ...] 
fn comm(mut base: Vec<(i32, Vec<i32>)>, ind: usize) -> Vec<(i32, Vec<i32>)>
{
    // Удостоверяемся, что 2-ой эллемент всегда не 0
    // В итоге будет выражение вида [[p0, n0, ...], ...]
    while base[ind].1.len() >= 2 && base[ind].1[1] == 0 {
        // Если то, что должно стоять на месте a равно 0, и справа от него есть еще эллементы
        // то мы складываем 0-ый и 2-ой и удаляем 1-ый и 2-ой
        if base[ind].1.len() > 2
        {
            base[ind].1[0] += base[ind].1[2];
            base[ind].1.remove(1);
            base[ind].1.remove(1);
        }
        // Если что-то типа a^+a^0, то просто удаляем a
        else {
            base[ind].1.remove(1);
        }
    }

    // Удостоверяемся, что 3-ий эллемент всегда не 0,
    // В итоге будет выражение вида [[p0, n0, p1, ...], ...]
    while  base[ind].1.len() > 2 && base[ind].1[2] == 0
    {
        if base[ind].1.len() == 3
        {
            base[ind].1.remove(2);
        }
        else {
            base[ind].1[1] += base[ind].1[3];
            base[ind].1.remove(2);
            base[ind].1.remove(2);
        }
    } 
    
    // for i in (2..base[ind].len()).step_by(2)
    // {
    //     while base[ind][i] != 0 
    //     {
    //         base[ind][i - 2]    += 1;
    //         base[ind][i]        -= 1;
    //         let mut arr: Vec<i32> = base[ind].clone();
    //         arr[i - 1]  -= 1;
    //         arr[i]      -= 1;
    // 
    //         base.push(arr);
    //     }
    //     base[ind][i - 1] += base[ind][i + 1];
    //     base[ind].remove(i);
    //     base[ind].remove(i);
    // }
    while base[ind].1.len() > 2
    {
        while base[ind].1[2] != 0
        {
            let mut arr: Vec<i32> = base[ind].1.clone();
            arr[1] -= 1;
            arr[2] -= 1;
            base.push((base[ind].0 * (arr[1] + 1), arr));

            base[ind].1[0] += 1;
            base[ind].1[2] -= 1;
        }
        if base[ind].1.len() > 3
        {
            base[ind].1[1] += base[ind].1[3];
            base[ind].1.remove(2);
            base[ind].1.remove(2);
        }
        else if base[ind].1.len() == 3 {
            base[ind].1.remove(2);
        }
    }


    if ind == base.len() - 1 
    {
        return base;
    }
    else {
        comm(base, ind + 1)
    }
    // base
}

/// Функция убирающая одинаковые степени
fn remov_dups(base: Vec<(i32, Vec<i32>)>) -> Vec<(i32, Vec<i32>)>
{
    let mut ans: Vec<(i32, Vec<i32>)> = Vec::new();
    let mut flag: bool;
    for i in 0..base.len()
    {
        flag = false;
        for j in 0..ans.len()
        {
            if base[i].1 == ans[j].1
            {
                ans[j].0 += base[i].0;
                flag = true;
            }
        }
        if !flag
        {
            ans.push(base[i].clone());
        }
    }

    return ans;
}

fn main() {
    // Масив в котором будут строки
    let mut ans: Vec<(i32, Vec<i32>)> = Vec::new();
    // Массив строки
    let mut arr: Vec<i32> = Vec::new();
    let mut line: String = String::new();

    match std::io::stdin().read_line(&mut line)
    {
        Ok(_) => println!("Строка была успешно прочитан"),
        Err(err) => println!("Ошибка {} чтения строки", err)
    };
    let nums: Vec<&str> = line.trim().split(" ").collect();
    // let first = nums[0];
    // nums.remove(0);

    for ch in nums
    {
        arr.push(ch.to_string().trim().parse().expect("Не смог перевести в число"));
    }
    ans.push((1, arr.clone()));

    // println!("Первый оператор a^{}\nПоследующие степени: {:?}", first, ans);
    // println!("Вы ввели строку {}", )
    ans = comm(ans, 0);
    // println!("{:?}", ans);
    // println!("{:?}", remov_dups(ans));

    ans = remov_dups(ans.clone());

    for i in 0..ans.len()
    {
        print!("{} + ", text::write_line(ans[i].clone()))
    }
}
