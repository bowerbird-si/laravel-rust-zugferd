<?php
declare(strict_types=1);

use horstoeko\zugferd\ZugferdDocumentBuilder as Builder;
use horstoeko\zugferd\ZugferdDocumentReader as Reader;
use horstoeko\zugferd\ZugferdDocumentValidator as Validator;

// Exercise a deterministic sequence of builder calls. Only synthetic cases are used.
function scenario(int $profile, int $seed): array
{
    $currency = ['EUR','USD','JPY','CHF','GBP'][$seed % 5];
    $text = ['Paper & ink', '紙 <白>', 'Crème "bleue"', '', 'Δοκιμή'][$seed % 5];
    $date = new DateTimeImmutable('2024-01-01 +'.($seed % 900).' days', new DateTimeZone('UTC'));
    $dateArg = fn($days) => ['date' => $date->modify("+$days days")->format('Y-m-d')];
    $rate = [0,5,7.7,19,21][intdiv($seed, 5) % 5];
    $cat = $rate == 0 ? 'Z' : 'S';
    $ops = [
        ['setDocumentInformation',"TEST-$seed", $seed % 7 ? '380' : '381', $dateArg(0), $currency],
        ['setDocumentSeller','Synthetic Seller / TEST', 'TEST-SELLER'],
        ['setDocumentSellerAddress','Imaginary Lane',null,null,'00000','Testville','DE'],
        ['addDocumentSellerVATRegistrationNumber','DE-INVALID-TEST'],
        ['setDocumentBuyer','Synthetic Buyer / TEST'],
        ['setDocumentBuyerAddress',null,null,null,'00000','Testville','FR'],
        ['setDocumentBuyerReference', $seed % 3 ? "REF-$seed" : ''],
        ['addDocumentNote',$text]
    ];
    $total = 0;
    for ($i=1; $i<=1+intdiv($seed,25)%4; ++$i) {
        $qty = [1,2.25,3,0.125][($i+$seed)%4];
        $price = [1.005,0.01,19.995,12,100.12345][($seed+$i)%5];
        $net = round($qty*$price,2);
        $total += $net;
        $ops[] = ['addNewPosition',(string)$i];
        $ops[] = ['setDocumentPositionProductDetails',"Item $i",$text];
        $ops[] = ['setDocumentPositionNetPrice',$price];
        $ops[] = ['setDocumentPositionQuantity',$qty,'C62'];
        $ops[] = ['addDocumentPositionTax',$cat,'VAT',$rate];
        $ops[] = ['setDocumentPositionLineSummation',$net];
    }
    $charge = $seed % 2 ? 0.05 : 0;
    $discount = $seed % 3 ? 0 : 0.01;
    foreach ([$charge,$discount] as $i=>$amount) {
        if ($amount) $ops[] = ['addDocumentAllowanceCharge',$amount,$i === 0,$cat,'VAT',$rate,null,null,null,null,null,null,$i?'Discount':'Shipping'];
    }
    $base = $total + $charge - $discount;
    $tax = round($base*$rate/100,2);
    $ops[] = ['addDocumentTax',$cat,'VAT',$base,$tax,$rate];
    $ops[] = ['addDocumentPaymentTerm',$text,$dateArg(30)];
    $ops[] = ['setDocumentSummation',$base+$tax,$base+$tax,$total,$charge,$discount,$base,$tax];
    return [$profile,$ops];
}

function build(array $scenario): string
{
    [$profile,$ops] = $scenario;
    $builder = Builder::createNew($profile);
    foreach ($ops as $args) {
        $method = array_shift($args);
        foreach ($args as $i=>$arg) {
            if (is_array($arg) && isset($arg['date'])) $args[$i] = new DateTimeImmutable($arg['date'],new DateTimeZone('UTC'));
        }
        $builder->$method(...$args);
    }
    return $builder->getContent();
}

function values(Reader $reader,string $getter): array
{
    $args = [];
    foreach ((new ReflectionMethod($reader,$getter))->getParameters() as $p) $args[$p->name] = null;
    $reader->$getter(...$args);
    array_walk_recursive($args, static function (&$value) {
        if ($value instanceof DateTimeInterface) $value = $value->format("Y-m-d");
    });
    return $args;
}

function snapshot(Reader $reader, bool $line = false): array
{
    $out = [];
    $groups = [];
    foreach ((new ReflectionClass(Reader::class))->getMethods(ReflectionMethod::IS_PUBLIC) as $m) {
        if ($m->class !== Reader::class || !str_starts_with($m->name,'first')) continue;
        $suffix = substr($m->name,5);
        if ($suffix === 'DocumentPosition') continue;
        $getter = match ($suffix) {
            'GetDocumentPaymentMeans' => 'getDocumentPaymentMeans',
            'DocumentPaymentTerms' => 'getDocumentPaymentTerm',
            'DocumentProductEndUserContactContact' => 'getDocumentProductEndUserContact',
            default => 'get'.$suffix
        };
        $groups[$getter] = $suffix;
    }
    $groups['getDocumentPositionAllowanceCharge2'] = 'DocumentPositionAllowanceCharge';
    foreach (['getDiscountTermsFromPaymentTerm','getPenaltyTermsFromPaymentTerm'] as $g) $groups[$g]='DocumentPaymentTerms';
    foreach ((new ReflectionClass(Reader::class))->getMethods(ReflectionMethod::IS_PUBLIC) as $m) {
        $g = $m->name;
        if ($m->class !== Reader::class || !str_starts_with($g,'get') || str_starts_with($g,'getDocumentPosition') !== $line) continue;
        if (!isset($groups[$g])) {
            $out[$g] = values($reader,$g);
            continue;
        }
        $first='first'.$groups[$g];
        $next='next'.$groups[$g];
        $out[$g]=[];
        for ($has=$reader->$first(); $has; $has=$reader->$next()) {
            $out[$g][] = values($reader,$g);
        }
    }
    if (!$line) {
        $out['lines']=[];
        for ($has=$reader->firstDocumentPosition();$has;$has=$reader->nextDocumentPosition()) $out['lines'][]=snapshot($reader,true);
    }
    return $out;
}

function inspectInvoice(string $xml, bool $validate): array
{
    $reader=Reader::readAndGuessFromContent($xml);
    $out=['profile'=>$reader->getProfileId(),'getters'=>snapshot($reader)];
    if ($validate) {
        $out['errors']=[];
        foreach ((new Validator($reader))->validateDocument() as $error) {
            $out['errors'][]=[$error->getPropertyPath(),$error->getMessage()];
        }
    }
    return $out;
}

// Each case carries the same textual inputs used in the typed reader and builder tests.
function setterCase(array $ops): array
{
    $outputs=[];
    foreach ([8,1,0,2,3,10] as $profile) {
        $builder=Builder::createNew($profile);
        foreach ($ops as $args) {
            $name=array_shift($args);
            $params=(new ReflectionMethod($builder,$name))->getParameters();
            foreach ($args as $i=>$arg) {
                $param=$params[$i];
                $args[$i]=match ($param->getType()?->getName()) {
                    'array'=>[],
                    'bool'=>$arg==='true',
                    'float'=>$arg===''?null:(float)$arg,
                    'int'=>(int)$arg,
                    'DateTimeInterface'=>new DateTimeImmutable($arg,new DateTimeZone('UTC')),
                    default=>$arg,
                };
            }
            $builder->$name(...$args);
        }
        $outputs[]=['profile'=>$profile,'sha256'=>hash('sha256',$builder->getContent())];
    }
    return ['ops'=>$ops,'outputs'=>$outputs];
}
